//! Document-start identity patches. All patch decisions and algorithms live in
//! Rust; JavaScript functions below are wasm-bindgen closures, never source text.

mod media_webrtc;
mod rendering;

use media_webrtc::{audio, media, rects, webrtc};
use rendering::{canvas, fonts, permissions, plugins, webgl};

use js_sys::{Array, Function, Object, Proxy, Reflect};
use std::{collections::HashSet, rc::Rc};
use wasm_bindgen::{JsCast, closure::Closure, prelude::*};

pub(super) type ResultValue = Result<JsValue, JsValue>;

pub(super) fn get(object: &JsValue, key: &str) -> JsValue {
    if object.is_null() || object.is_undefined() {
        return JsValue::UNDEFINED;
    }
    let boxed;
    let receiver = if object.is_object() || object.is_function() {
        object
    } else {
        boxed = call(
            &get(&js_sys::global(), "Object"),
            &JsValue::UNDEFINED,
            &array(std::slice::from_ref(object)),
        )
        .unwrap_or(JsValue::UNDEFINED);
        &boxed
    };
    Reflect::get(receiver, &key.into()).unwrap_or(JsValue::UNDEFINED)
}
pub(super) fn set(object: &JsValue, key: &str, value: &JsValue) -> Result<(), JsValue> {
    if Reflect::set(object, &key.into(), value)? {
        Ok(())
    } else {
        Err("Identity property is not writable".into())
    }
}
pub(super) fn array(values: &[JsValue]) -> Array {
    values.iter().cloned().collect()
}
pub(super) fn call(function: &JsValue, receiver: &JsValue, args: &Array) -> ResultValue {
    Reflect::apply(
        function
            .dyn_ref::<Function>()
            .ok_or_else(|| JsValue::from_str("Identity target is not callable"))?,
        receiver,
        args,
    )
}
pub(super) fn method(receiver: &JsValue, key: &str, args: &[JsValue]) -> ResultValue {
    call(&get(receiver, key), receiver, &array(args))
}
pub(super) fn truth(value: &JsValue) -> bool {
    value.is_truthy()
}
pub(super) fn text(value: &JsValue) -> String {
    value
        .as_string()
        .or_else(|| {
            call(
                &get(&js_sys::global(), "String"),
                &JsValue::UNDEFINED,
                &array(std::slice::from_ref(value)),
            )
            .ok()
            .and_then(|value| value.as_string())
        })
        .unwrap_or_default()
}
pub(super) fn number(value: &JsValue) -> f64 {
    value
        .as_f64()
        .or_else(|| {
            call(
                &get(&js_sys::global(), "Number"),
                &JsValue::UNDEFINED,
                &array(std::slice::from_ref(value)),
            )
            .ok()
            .and_then(|value| value.as_f64())
        })
        .unwrap_or(f64::NAN)
}
pub(super) fn uint(value: f64) -> u32 {
    if value.is_finite() {
        value.trunc().rem_euclid(4294967296.0) as u32
    } else {
        0
    }
}
pub(super) fn length(value: &JsValue) -> u32 {
    uint(number(&get(value, "length")))
}
pub(super) fn object(fields: &[(&str, JsValue)]) -> JsValue {
    let out = Object::new();
    for (key, value) in fields {
        let _ = set(out.as_ref(), key, value);
    }
    out.into()
}
pub(super) fn descriptor(object: &JsValue, key: &str) -> JsValue {
    Reflect::get_own_property_descriptor::<JsValue>(object.unchecked_ref(), &key.into())
        .unwrap_or(JsValue::UNDEFINED)
}
pub(super) fn define(object: &JsValue, key: &str, value: &JsValue) -> Result<(), JsValue> {
    if Reflect::define_property::<JsValue>(
        object.unchecked_ref(),
        &key.into(),
        value.unchecked_ref(),
    )? {
        Ok(())
    } else {
        Err("Identity property cannot be configured".into())
    }
}
pub(super) fn delete(object: &JsValue, key: &str) {
    let _ = Reflect::delete_property::<JsValue>(object.unchecked_ref(), &key.into());
}
pub(super) fn prototype(global: &JsValue, name: &str) -> JsValue {
    get(&get(global, name), "prototype")
}
pub(super) fn copy_array(value: &JsValue) -> ResultValue {
    method(value, "slice", &[])
}
pub(super) fn callback<F>(function: F) -> JsValue
where
    F: FnMut(JsValue) -> ResultValue + 'static,
{
    // JS owns these closures. wasm-bindgen's weak finalization releases Rust
    // captures when the corresponding function becomes unreachable. Installed
    // prototype methods remain rooted by their page realm until navigation.
    Closure::wrap(Box::new(function) as Box<dyn FnMut(JsValue) -> ResultValue>).into_js_value()
}

pub(super) struct Context {
    pub(super) config: JsValue,
    pub(super) global: JsValue,
    masked: JsValue,
    target: JsValue,
}
impl Context {
    pub(super) fn inert_target(&self, name: &str, arity: u32) -> JsValue {
        // A bound native callable supplies a non-constructable target without
        // authoring or evaluating a JavaScript function body. Each target has
        // independent metadata; changing it never mutates a browser intrinsic.
        let Ok(target) = method(&self.target, "bind", &[JsValue::UNDEFINED]) else {
            return self.target.clone();
        };
        let _ = define(
            &target,
            "name",
            &object(&[("value", name.into()), ("configurable", true.into())]),
        );
        let _ = define(
            &target,
            "length",
            &object(&[("value", arity.into()), ("configurable", true.into())]),
        );
        target
    }
    pub(super) fn cfg(&self, key: &str) -> JsValue {
        get(&self.config, key)
    }
    pub(super) fn mode(&self, key: &str) -> String {
        text(&self.cfg(key))
    }
    pub(super) fn seed(&self) -> u32 {
        uint(number(&self.cfg("seed")))
    }
    pub(super) fn mask(&self, function: &JsValue, name: &str) {
        let _ = method(&self.masked, "set", &[function.clone(), name.into()]);
    }
    pub(super) fn wrap<F>(&self, target: &JsValue, name: &str, function: F) -> JsValue
    where
        F: FnMut(JsValue, JsValue, Array) -> ResultValue + 'static,
    {
        let closure = Closure::wrap(
            Box::new(function) as Box<dyn FnMut(JsValue, JsValue, Array) -> ResultValue>
        )
        .into_js_value();
        let handler = object(&[("apply", closure)]);
        let proxy: JsValue = Proxy::new(target, handler.unchecked_ref()).into();
        self.mask(&proxy, name);
        proxy
    }
    pub(super) fn getter<F>(&self, owner: &JsValue, key: &str, function: F) -> Result<(), JsValue>
    where
        F: FnMut(JsValue, JsValue, Array) -> ResultValue + 'static,
    {
        let getter = self.wrap(&self.inert_target("", 0), &format!("get {key}"), function);
        define(
            owner,
            key,
            &object(&[
                ("get", getter),
                ("configurable", true.into()),
                ("enumerable", true.into()),
            ]),
        )
    }
    pub(super) fn constant(&self, owner: &JsValue, key: &str, value: JsValue) {
        let _ = self.getter(owner, key, move |_, _, _| Ok(value.clone()));
    }
}

#[derive(Clone)]
pub(super) struct Random(pub(super) u32);
impl Random {
    pub(super) fn new(seed: u32) -> Self {
        Self(if seed == 0 { 1 } else { seed })
    }
    pub(super) fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        self.0 as f64 / 4294967296.0
    }
    pub(super) fn hex(&mut self, count: usize) -> String {
        (0..count)
            .map(|_| b"0123456789abcdef"[(self.next() * 16.0).floor() as usize] as char)
            .collect()
    }
}
pub(super) fn geometry_seed(seed: u32, width: &JsValue, height: &JsValue) -> u32 {
    seed ^ uint(number(width) * 73856093.0) ^ uint(number(height) * 19349663.0)
}

/// Apply synchronously in the page's main realm before any page script runs.
/// Optional browser surfaces are patched independently, as with the prior
/// document-start implementation; unavailable APIs do not prevent later patches.
#[wasm_bindgen]
pub fn apply_identity(config: JsValue) -> Result<(), JsValue> {
    if !config.is_object() {
        return Err("Identity configuration must be an object".into());
    }
    let global: JsValue = js_sys::global().into();
    let target = get(&prototype(&global, "Function"), "toString");
    let weak_map = get(&global, "WeakMap");
    let masked: JsValue =
        Reflect::construct::<fn() -> JsValue>(weak_map.unchecked_ref(), &Array::new())?;
    let context = Rc::new(Context {
        config,
        global,
        masked,
        target,
    });
    let c = context.clone();
    let handler = Closure::wrap(Box::new(
        move |target: JsValue, receiver: JsValue, args: Array| -> ResultValue {
            if truth(&method(&c.masked, "has", std::slice::from_ref(&receiver))?) {
                let name = text(&method(&c.masked, "get", &[receiver])?);
                Ok(format!("function {name}() {{ [native code] }}").into())
            } else {
                call(&target, &receiver, &args)
            }
        },
    )
        as Box<dyn FnMut(JsValue, JsValue, Array) -> ResultValue>)
    .into_js_value();
    let proxy: JsValue = Proxy::new(
        &context.target,
        object(&[("apply", handler)]).unchecked_ref(),
    )
    .into();
    set(&prototype(&context.global, "Function"), "toString", &proxy)?;
    navigator(&context);
    let _ = user_agent(&context);
    let _ = chrome(&context);
    let _ = plugins(&context);
    let _ = permissions(&context);
    for name in ["WebGLRenderingContext", "WebGL2RenderingContext"] {
        let _ = webgl(&context, name);
    }
    let _ = canvas(&context);
    let _ = fonts(&context);
    let mut random = Random::new(context.seed());
    let _ = media(&context, &mut random);
    let _ = rects(&context, &mut random);
    let _ = audio(&context);
    let nav = prototype(&context.global, "Navigator");
    let c = context.clone();
    let getter = context.wrap(
        &context.inert_target("doNotTrack", 0),
        "doNotTrack",
        move |_, _, _| {
            Ok(if truth(&c.cfg("doNotTrack")) {
                "1".into()
            } else {
                JsValue::NULL
            })
        },
    );
    let _ = define(
        &nav,
        "doNotTrack",
        &object(&[("get", getter), ("configurable", true.into())]),
    );
    let _ = webrtc(&context);
    Ok(())
}

fn navigator(context: &Rc<Context>) {
    let nav = get(&context.global, "navigator");
    let proto: JsValue = Object::get_prototype_of(&nav).into();
    delete(&proto, "webdriver");
    delete(&nav, "webdriver");
    let proto = prototype(&context.global, "Navigator");
    context.constant(&proto, "webdriver", false.into());
    for key in ["platform", "hardwareConcurrency", "maxTouchPoints"] {
        context.constant(&proto, key, context.cfg(key));
    }
    let c = context.clone();
    let _ = context.getter(&proto, "languages", move |_, _, _| {
        let languages = copy_array(&c.cfg("languages"))?;
        method(&get(&c.global, "Object"), "freeze", &[languages])
    });
    if truth(&context.cfg("deviceMemory")) {
        context.constant(&proto, "deviceMemory", context.cfg("deviceMemory"));
    } else {
        delete(&proto, "deviceMemory");
        delete(&nav, "deviceMemory");
    }
    if number(&context.cfg("maxTouchPoints")) > 0.0 {
        if !Reflect::has(&context.global, &"ontouchstart".into()).unwrap_or(false) {
            let _ = define(
                &context.global,
                "ontouchstart",
                &object(&[
                    ("value", JsValue::NULL),
                    ("writable", true.into()),
                    ("configurable", true.into()),
                ]),
            );
        }
    } else {
        delete(&context.global, "ontouchstart");
    }
    context.constant(
        &context.global,
        "devicePixelRatio",
        context.cfg("devicePixelRatio"),
    );
}
fn brands(context: &Context, full: bool) -> JsValue {
    let input = context.cfg("uaBrands");
    let out = Array::new();
    for i in 0..length(&input) {
        let brand = get(&get(&input, &i.to_string()), "brand");
        let version = if full {
            if brand.as_string().as_deref() == Some("Not-A.Brand") {
                "99.0.0.0".into()
            } else {
                context.cfg("fullVersion")
            }
        } else {
            get(&get(&input, &i.to_string()), "version")
        };
        out.push(&object(&[("brand", brand), ("version", version)]));
    }
    out.into()
}
fn user_agent(context: &Rc<Context>) -> Result<(), JsValue> {
    if !truth(&get(&context.global, "NavigatorUAData")) {
        return Ok(());
    }
    if !truth(&context.cfg("hasUaData")) {
        delete(&prototype(&context.global, "Navigator"), "userAgentData");
        return Ok(());
    }
    let proto = prototype(&context.global, "NavigatorUAData");
    let c = context.clone();
    context.getter(&proto, "brands", move |_, _, _| Ok(brands(&c, false)))?;
    context.constant(&proto, "mobile", context.cfg("isMobile"));
    context.constant(&proto, "platform", context.cfg("uaPlatform"));
    let original = get(&proto, "getHighEntropyValues");
    let c = context.clone();
    let function = context.wrap(
        &original,
        "getHighEntropyValues",
        move |target, receiver, args| {
            let output = call(&target, &receiver, &array(&[args.get(0)]))?;
            let promise: JsValue = js_sys::Promise::resolve(&output).into();
            let recover = callback(|_| Ok(Object::new().into()));
            let promise = method(&promise, "catch", &[recover])?;
            let c = c.clone();
            let hints = args.get(0);
            let then = callback(move |base| {
                let out: JsValue = Object::new().into();
                method(&get(&c.global, "Object"), "assign", &[out.clone(), base])?;
                set(&out, "brands", &brands(&c, false))?;
                set(&out, "mobile", &c.cfg("isMobile"))?;
                set(&out, "platform", &c.cfg("uaPlatform"))?;
                let want = if Array::is_array(&hints) {
                    hints.clone()
                } else {
                    Array::new().into()
                };
                for (hint, key) in [
                    ("platformVersion", "platformVersion"),
                    ("architecture", "architecture"),
                    ("uaFullVersion", "fullVersion"),
                ] {
                    if truth(&method(&want, "includes", &[hint.into()])?) {
                        set(&out, hint, &c.cfg(key))?;
                    }
                }
                for (hint, value) in [
                    ("bitness", "64".into()),
                    (
                        "model",
                        if truth(&c.cfg("deviceModel")) {
                            c.cfg("deviceModel")
                        } else {
                            "".into()
                        },
                    ),
                    ("fullVersionList", brands(&c, true)),
                    ("wow64", false.into()),
                    (
                        "formFactors",
                        array(&[if truth(&c.cfg("isMobile")) {
                            "Mobile".into()
                        } else {
                            "Desktop".into()
                        }])
                        .into(),
                    ),
                ] {
                    if truth(&method(&want, "includes", &[hint.into()])?) {
                        set(&out, hint, &value)?;
                    }
                }
                Ok(out)
            });
            method(&promise, "then", &[then])
        },
    );
    set(&proto, "getHighEntropyValues", &function)
}
fn chrome(context: &Context) -> Result<(), JsValue> {
    if !truth(&get(&context.global, "chrome")) {
        set(&context.global, "chrome", &Object::new().into())?;
    }
    let chrome = get(&context.global, "chrome");
    if !truth(&get(&chrome, "runtime")) {
        set(&chrome, "runtime", &Object::new().into())?;
    }
    if !truth(&get(&chrome, "app")) {
        set(&chrome, "app", &object(&[("isInstalled", false.into())]))?;
    }
    Ok(())
}
pub(super) fn collection(
    context: &Context,
    items: Vec<JsValue>,
    proto: &JsValue,
    key: &str,
) -> ResultValue {
    let out: JsValue = Object::new().into();
    for (i, value) in items.iter().enumerate() {
        set(&out, &i.to_string(), value)?;
    }
    define(
        &out,
        "length",
        &object(&[
            ("value", (items.len() as u32).into()),
            ("enumerable", false.into()),
        ]),
    )?;
    let by_index = items.clone();
    let function = context.wrap(&context.inert_target("", 1), "item", move |_, _, args| {
        let key = text(&args.get(0));
        Ok(key
            .parse::<usize>()
            .ok()
            .filter(|i| i.to_string() == key)
            .and_then(|i| by_index.get(i).cloned())
            .unwrap_or(JsValue::NULL))
    });
    set(&out, "item", &function)?;
    let key = key.to_owned();
    let function = context.wrap(
        &context.inert_target("", 1),
        "namedItem",
        move |_, _, args| {
            Ok(items
                .iter()
                .find(|value| Object::is(&get(value, &key), &args.get(0)))
                .cloned()
                .unwrap_or(JsValue::NULL))
        },
    );
    set(&out, "namedItem", &function)?;
    Reflect::set_prototype_of::<JsValue>(out.unchecked_ref(), proto.unchecked_ref())?;
    Ok(out)
}
