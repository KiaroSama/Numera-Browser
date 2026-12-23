use super::*;

pub(super) fn plugins(context: &Rc<Context>) -> Result<(), JsValue> {
    let navigator = get(&context.global, "navigator");
    if length(&get(&navigator, "plugins")) != 0
        || ["PluginArray", "MimeTypeArray", "Plugin", "MimeType"]
            .iter()
            .any(|name| !truth(&get(&context.global, name)))
    {
        return Ok(());
    }
    let mut mimes = Vec::new();
    for mime in ["application/pdf", "text/pdf"] {
        let value = object(&[
            ("type", mime.into()),
            ("suffixes", "pdf".into()),
            ("description", "Portable Document Format".into()),
        ]);
        Reflect::set_prototype_of::<JsValue>(
            value.unchecked_ref(),
            prototype(&context.global, "MimeType").unchecked_ref(),
        )?;
        mimes.push(value);
    }
    let mut plugins = Vec::new();
    for name in [
        "PDF Viewer",
        "Chrome PDF Viewer",
        "Chromium PDF Viewer",
        "Microsoft Edge PDF Viewer",
        "WebKit built-in PDF",
    ] {
        // Native Plugin getters are read-only. Install the synthetic own fields
        // before adopting Plugin.prototype, exactly as the source did.
        let value = collection(
            context,
            mimes.clone(),
            &prototype(&context.global, "Object"),
            "type",
        )?;
        for (key, text) in [
            ("name", name),
            ("filename", "internal-pdf-viewer"),
            ("description", "Portable Document Format"),
        ] {
            set(&value, key, &text.into())?;
        }
        Reflect::set_prototype_of::<JsValue>(
            value.unchecked_ref(),
            prototype(&context.global, "Plugin").unchecked_ref(),
        )?;
        plugins.push(value);
    }
    let plugins = collection(
        context,
        plugins,
        &prototype(&context.global, "PluginArray"),
        "name",
    )?;
    let mimes = collection(
        context,
        mimes,
        &prototype(&context.global, "MimeTypeArray"),
        "type",
    )?;
    let proto = prototype(&context.global, "Navigator");
    context.constant(&proto, "plugins", plugins);
    context.constant(&proto, "mimeTypes", mimes);
    Ok(())
}
pub(super) fn permissions(context: &Rc<Context>) -> Result<(), JsValue> {
    let permissions = get(&get(&context.global, "navigator"), "permissions");
    let original = get(&permissions, "query");
    if !original.is_function() {
        return Ok(());
    }
    let c = context.clone();
    let bound_receiver = permissions.clone();
    let function = context.wrap(&original, "query", move |target, _, args| {
        let params = args.get(0);
        if truth(&params) && get(&params, "name").as_string().as_deref() == Some("notifications") {
            Ok(js_sys::Promise::resolve(&object(&[
                ("state", get(&get(&c.global, "Notification"), "permission")),
                ("onchange", JsValue::NULL),
            ]))
            .into())
        } else {
            call(&target, &bound_receiver, &array(&[params]))
        }
    });
    set(&permissions, "query", &function)
}
pub(super) fn webgl(context: &Rc<Context>, name: &str) -> Result<(), JsValue> {
    let proto = prototype(&context.global, name);
    if !truth(&proto) {
        return Ok(());
    }
    let c = context.clone();
    let original = get(&proto, "getParameter");
    let function = context.wrap(
        &original,
        "getParameter",
        move |target, receiver, args| match args.get(0).as_f64() {
            Some(37445.0) => Ok(c.cfg("webglVendor")),
            Some(37446.0) => Ok(c.cfg("webglRenderer")),
            _ => call(&target, &receiver, &array(&[args.get(0)])),
        },
    );
    set(&proto, "getParameter", &function)?;
    let original = get(&proto, "readPixels");
    if context.mode("webglImage") == "real" || !original.is_function() {
        return Ok(());
    }
    let seed = context.seed();
    let function = context.wrap(&original, "readPixels", move |target, receiver, args| {
        let out = call(&target, &receiver, &args)?;
        let pixels = args.get(6);
        if truth(&pixels) {
            let mut random = Random::new(geometry_seed(seed, &args.get(2), &args.get(3)));
            for i in (0..length(&pixels)).step_by(4) {
                if random.next() < 0.02 {
                    let key = i.to_string();
                    let _ = set(
                        &pixels,
                        &key,
                        &(uint(number(&get(&pixels, &key))) ^ 1).into(),
                    );
                }
            }
        }
        Ok(out)
    });
    set(&proto, "readPixels", &function)
}

struct Canvas {
    context: Rc<Context>,
    get_image: JsValue,
}
impl Canvas {
    fn blank(&self, canvas: &JsValue) -> ResultValue {
        let copy = method(
            &get(&self.context.global, "document"),
            "createElement",
            &["canvas".into()],
        )?;
        for key in ["width", "height"] {
            let value = get(canvas, key);
            set(&copy, key, &if truth(&value) { value } else { 1.into() })?;
        }
        Ok(copy)
    }
    fn noisy(&self, canvas: &JsValue) -> Result<Option<JsValue>, JsValue> {
        if self.context.mode("canvas") == "block" {
            return self.blank(canvas).map(Some);
        }
        let ctx = method(canvas, "getContext", &["2d".into()])?;
        let mut is_gl = false;
        if !truth(&ctx) && self.context.mode("webglImage") != "real" {
            for kind in ["webgl", "webgl2", "experimental-webgl"] {
                if truth(&method(canvas, "getContext", &[kind.into()])?) {
                    is_gl = true;
                    break;
                }
            }
        }
        let width = get(canvas, "width");
        let height = get(canvas, "height");
        if !(truth(&ctx) || is_gl) || !truth(&width) || !truth(&height) {
            return Ok(None);
        }
        let copy = self.blank(canvas)?;
        let ctx = method(&copy, "getContext", &["2d".into()])?;
        method(&ctx, "drawImage", &[canvas.clone(), 0.into(), 0.into()])?;
        let image = call(
            &self.get_image,
            &ctx,
            &array(&[0.into(), 0.into(), width.clone(), height.clone()]),
        )?;
        let pixels = get(&image, "data");
        let mut random = Random::new(geometry_seed(self.context.seed(), &width, &height));
        for i in (0..length(&pixels)).step_by(4) {
            if random.next() < 0.02 {
                for offset in 0..3 {
                    let key = (i + offset).to_string();
                    set(
                        &pixels,
                        &key,
                        &(uint(number(&get(&pixels, &key))) ^ uint(random.next() * 2.0)).into(),
                    )?;
                }
            }
        }
        method(&ctx, "putImageData", &[image, 0.into(), 0.into()])?;
        Ok(Some(copy))
    }
}
pub(super) fn canvas(context: &Rc<Context>) -> Result<(), JsValue> {
    if context.mode("canvas") == "real" {
        return Ok(());
    }
    let proto = prototype(&context.global, "HTMLCanvasElement");
    let ctx_proto = prototype(&context.global, "CanvasRenderingContext2D");
    let original_get = get(&ctx_proto, "getImageData");
    let canvas = Rc::new(Canvas {
        context: context.clone(),
        get_image: original_get.clone(),
    });
    for name in ["toDataURL", "toBlob"] {
        let original = get(&proto, name);
        if !original.is_function() {
            continue;
        }
        let canvas = canvas.clone();
        let function = context.wrap(&original, name, move |target, receiver, args| {
            if let Ok(Some(copy)) = canvas.noisy(&receiver)
                && let Ok(out) = call(&target, &copy, &args)
            {
                return Ok(out);
            }
            call(&target, &receiver, &args)
        });
        set(&proto, name, &function)?;
    }
    if original_get.is_function() {
        let function = context.wrap(
            &original_get,
            "getImageData",
            move |target, receiver, args| {
                if let Ok(Some(copy)) = canvas.noisy(&get(&receiver, "canvas"))
                    && let Ok(ctx) = method(&copy, "getContext", &["2d".into()])
                    && let Ok(out) = call(&target, &ctx, &args)
                {
                    return Ok(out);
                }
                call(&target, &receiver, &args)
            },
        );
        set(&ctx_proto, "getImageData", &function)?;
    }
    Ok(())
}

const GENERIC_FONTS: &[&str] = &[
    "serif",
    "sans-serif",
    "monospace",
    "cursive",
    "fantasy",
    "system-ui",
    "ui-sans-serif",
    "ui-serif",
    "ui-monospace",
    "ui-rounded",
    "-apple-system",
];
fn font_prefix(spec: &str) -> &str {
    let trimmed = spec.trim_start_matches(crate::webrtc_rules::ecma_whitespace);
    let end = trimmed
        .find(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_' || ch == '.'))
        .unwrap_or(trimmed.len());
    if end > 0 && trimmed[end..].starts_with(crate::webrtc_rules::ecma_whitespace) {
        trimmed[end..].trim_start_matches(crate::webrtc_rules::ecma_whitespace)
    } else {
        spec
    }
}
fn first_family(spec: &str) -> String {
    spec.split(',')
        .next()
        .unwrap_or("")
        .replace(['\'', '"'], "")
        .trim_matches(crate::webrtc_rules::ecma_whitespace)
        .to_lowercase()
}
fn hidden_font(spec: &str, installed: &HashSet<String>) -> bool {
    let family = first_family(spec);
    !family.is_empty() && !GENERIC_FONTS.contains(&family.as_str()) && !installed.contains(&family)
}
fn fallback(spec: &str) -> String {
    let remaining = spec.split(',').skip(1).collect::<Vec<_>>().join(",");
    let remaining = remaining.trim_matches(crate::webrtc_rules::ecma_whitespace);
    if remaining.is_empty() {
        "sans-serif".into()
    } else {
        remaining.into()
    }
}
pub(super) fn fonts(context: &Rc<Context>) -> Result<(), JsValue> {
    let fonts = get(&get(&context.global, "document"), "fonts");
    let check = get(&fonts, "check");
    let configured = context.cfg("fonts");
    if context.mode("fontMode") == "real" || length(&configured) == 0 || !check.is_function() {
        return Ok(());
    }
    let installed: Rc<HashSet<String>> = Rc::new(
        (0..length(&configured))
            .map(|i| text(&get(&configured, &i.to_string())).to_lowercase())
            .collect(),
    );
    let available = installed.clone();
    let font_set = fonts.clone();
    let function = context.wrap(&check, "check", move |target, _, args| {
        let family = first_family(font_prefix(&text(&args.get(0))));
        if GENERIC_FONTS.contains(&family.as_str()) {
            call(&target, &font_set, &array(&[args.get(0), args.get(1)]))
        } else {
            Ok(available.contains(&family).into())
        }
    });
    set(&fonts, "check", &function)?;
    let proto = prototype(&context.global, "HTMLElement");
    for prop in ["offsetWidth", "offsetHeight"] {
        let d = descriptor(&proto, prop);
        let getter = get(&d, "get");
        if !getter.is_function() {
            continue;
        }
        let available = installed.clone();
        let function = context.wrap(&getter, prop, move |target, receiver, _| {
            let style = get(&receiver, "style");
            let previous = get(&style, "fontFamily");
            let spec = text(&previous);
            if truth(&previous)
                && hidden_font(&spec, &available)
                && set(&style, "fontFamily", &fallback(&spec).into()).is_ok()
                && let Ok(value) = call(&target, &receiver, &Array::new())
                && set(&style, "fontFamily", &previous).is_ok()
            {
                return Ok(value);
            }
            call(&target, &receiver, &Array::new())
        });
        define(
            &proto,
            prop,
            &object(&[
                ("get", function),
                ("enumerable", get(&d, "enumerable")),
                ("configurable", true.into()),
            ]),
        )?;
    }
    let proto = prototype(&context.global, "CanvasRenderingContext2D");
    let original = get(&proto, "measureText");
    if original.is_function() {
        let function = context.wrap(&original, "measureText", move |target, receiver, args| {
            let previous = get(&receiver, "font");
            let spec = if truth(&previous) {
                text(&previous)
            } else {
                String::new()
            };
            let family = font_prefix(&spec);
            if hidden_font(family, &installed) {
                let replacement = spec.replacen(family, &fallback(family), 1);
                if set(&receiver, "font", &replacement.into()).is_ok()
                    && let Ok(value) = call(&target, &receiver, &array(&[args.get(0)]))
                    && set(&receiver, "font", &previous).is_ok()
                {
                    return Ok(value);
                }
            }
            call(&target, &receiver, &array(&[args.get(0)]))
        });
        set(&proto, "measureText", &function)?;
    }
    Ok(())
}
