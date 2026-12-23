use super::*;

pub(super) fn media(context: &Rc<Context>, random: &mut Random) -> Result<(), JsValue> {
    if context.mode("mediaMode") == "real" {
        return Ok(());
    }
    let media = get(&get(&context.global, "navigator"), "mediaDevices");
    let original = get(&media, "enumerateDevices");
    if !original.is_function() {
        return Ok(());
    }
    let values: JsValue = Reflect::construct::<fn() -> JsValue>(
        get(&context.global, "WeakMap").unchecked_ref(),
        &Array::new(),
    )?;
    let proto = prototype(&context.global, "MediaDeviceInfo");
    for key in ["deviceId", "kind", "label", "groupId"] {
        let d = descriptor(&proto, key);
        let getter = get(&d, "get");
        if !getter.is_function() {
            continue;
        }
        let values = values.clone();
        let function = context.wrap(
            &getter,
            &format!("get {key}"),
            move |target, receiver, _| {
                let own = method(&values, "get", std::slice::from_ref(&receiver))?;
                if truth(&own) {
                    Ok(get(&own, key))
                } else {
                    call(&target, &receiver, &Array::new())
                }
            },
        );
        define(
            &proto,
            key,
            &object(&[
                ("get", function),
                ("enumerable", get(&d, "enumerable")),
                ("configurable", true.into()),
            ]),
        )?;
    }
    let devices = Array::new();
    for (key, kind) in [
        ("cameras", "videoinput"),
        ("microphones", "audioinput"),
        ("speakers", "audiooutput"),
    ] {
        let count = number(&context.cfg(key));
        let mut i = 0.0;
        while i < count {
            let base = if kind != "audiooutput" && truth(&get(&context.global, "InputDeviceInfo")) {
                prototype(&context.global, "InputDeviceInfo")
            } else {
                proto.clone()
            };
            let device = method(&get(&context.global, "Object"), "create", &[base])?;
            let own = object(&[
                ("deviceId", random.hex(64).into()),
                ("kind", kind.into()),
                ("label", "".into()),
                ("groupId", random.hex(64).into()),
            ]);
            method(&values, "set", &[device.clone(), own])?;
            devices.push(&device);
            i += 1.0;
        }
    }
    let function = context.wrap(&original, "enumerateDevices", move |_, _, _| {
        Ok(js_sys::Promise::resolve(&copy_array(devices.as_ref())?).into())
    });
    set(&media, "enumerateDevices", &function)
}
fn shift(context: &Context, rect: JsValue, jitter: f64) -> ResultValue {
    if !truth(&rect) {
        return Ok(rect);
    }
    let mut fields = Vec::new();
    for key in [
        "x", "y", "width", "height", "top", "right", "bottom", "left",
    ] {
        let value = get(&rect, key);
        let value = match value.as_f64() {
            Some(v) if v != 0.0 => JsValue::from_f64(v + v * jitter),
            _ => value,
        };
        fields.push((key, value));
    }
    for (key, value) in fields {
        let function = context.wrap(
            &context.inert_target("", 0),
            &format!("get {key}"),
            move |_, _, _| Ok(value.clone()),
        );
        let _ = define(
            &rect,
            key,
            &object(&[("get", function), ("configurable", true.into())]),
        );
    }
    Ok(rect)
}
pub(super) fn rects(context: &Rc<Context>, random: &mut Random) -> Result<(), JsValue> {
    if context.mode("clientRects") == "real" {
        return Ok(());
    }
    let jitter = (random.next() - 0.5) * 0.0002;
    for (owner, name) in [
        ("Element", "getBoundingClientRect"),
        ("Element", "getClientRects"),
        ("Range", "getBoundingClientRect"),
    ] {
        let proto = prototype(&context.global, owner);
        let original = get(&proto, name);
        if !original.is_function() {
            continue;
        }
        let c = context.clone();
        let function = context.wrap(&original, name, move |target, receiver, args| {
            let rect = call(&target, &receiver, &args)?;
            if name == "getClientRects" {
                for i in 0..length(&rect) {
                    shift(&c, get(&rect, &i.to_string()), jitter)?;
                }
                Ok(rect)
            } else {
                shift(&c, rect, jitter)
            }
        });
        set(&proto, name, &function)?;
    }
    Ok(())
}
pub(super) fn audio(context: &Rc<Context>) -> Result<(), JsValue> {
    if context.mode("audio") == "real" {
        return Ok(());
    }
    let proto = prototype(&context.global, "AnalyserNode");
    let original = get(&proto, "getFloatFrequencyData");
    if original.is_function() {
        let seed = context.seed();
        let function = context.wrap(
            &original,
            "getFloatFrequencyData",
            move |target, receiver, args| {
                let out = call(&target, &receiver, &args)?;
                let data = args.get(0);
                let mut random = Random::new(seed ^ 0x5eed1);
                for i in (0..length(&data)).step_by(100) {
                    let key = i.to_string();
                    set(
                        &data,
                        &key,
                        &(number(&get(&data, &key)) + (random.next() - 0.5) * 1e-7).into(),
                    )?;
                }
                Ok(out)
            },
        );
        set(&proto, "getFloatFrequencyData", &function)?;
    }
    let proto = prototype(&context.global, "AudioBuffer");
    let original = get(&proto, "getChannelData");
    if original.is_function() {
        let noised: JsValue = Reflect::construct::<fn() -> JsValue>(
            get(&context.global, "WeakSet").unchecked_ref(),
            &Array::new(),
        )?;
        let seed = context.seed();
        let function = context.wrap(
            &original,
            "getChannelData",
            move |target, receiver, args| {
                let channel = args.get(0);
                let data = call(&target, &receiver, &array(std::slice::from_ref(&channel)))?;
                if !truth(&method(&noised, "has", std::slice::from_ref(&data))?) {
                    method(&noised, "add", std::slice::from_ref(&data))?;
                    let mut random = Random::new(seed ^ 0x5eed2 ^ uint(number(&channel)));
                    for i in (0..length(&data)).step_by(500) {
                        let key = i.to_string();
                        set(
                            &data,
                            &key,
                            &(number(&get(&data, &key)) + (random.next() - 0.5) * 1e-7).into(),
                        )?;
                    }
                }
                Ok(data)
            },
        );
        set(&proto, "getChannelData", &function)?;
    }
    Ok(())
}

fn scrub_sdp(value: JsValue) -> JsValue {
    match value.as_string() {
        Some(sdp) => crate::webrtc_rules::scrub_sdp(&sdp).into(),
        None => value,
    }
}
fn drop_candidate(event: &JsValue) -> bool {
    let line = get(&get(event, "candidate"), "candidate");
    if truth(&line) {
        crate::webrtc_rules::drop_candidate(Some(&text(&line)))
    } else {
        crate::webrtc_rules::drop_candidate(None)
    }
}
fn proxy<F>(target: &JsValue, function: F) -> JsValue
where
    F: FnMut(JsValue, JsValue, Array) -> ResultValue + 'static,
{
    let closure =
        Closure::wrap(Box::new(function) as Box<dyn FnMut(JsValue, JsValue, Array) -> ResultValue>)
            .into_js_value();
    Proxy::new(target, object(&[("apply", closure)]).unchecked_ref()).into()
}
fn listener(function: &JsValue) -> JsValue {
    proxy(function, |target, receiver, args| {
        if drop_candidate(&args.get(0)) {
            Ok(JsValue::UNDEFINED)
        } else {
            call(&target, &receiver, &args)
        }
    })
}
fn description(context: &Context, desc: JsValue) -> ResultValue {
    if !truth(&desc) {
        return Ok(desc);
    }
    let kind = get(&desc, "type");
    let sdp = scrub_sdp(get(&desc, "sdp"));
    let out = object(&[("type", kind.clone()), ("sdp", sdp.clone())]);
    let function = proxy(&context.inert_target("toJSON", 0), move |_, _, _| {
        Ok(object(&[("type", kind.clone()), ("sdp", sdp.clone())]))
    });
    set(&out, "toJSON", &function)?;
    Ok(out)
}
pub(super) fn webrtc(context: &Rc<Context>) -> Result<(), JsValue> {
    let mode = crate::webrtc_rules::mode(&context.mode("webrtc"));
    if mode == crate::webrtc_rules::Mode::Disabled {
        for key in [
            "RTCPeerConnection",
            "webkitRTCPeerConnection",
            "RTCDataChannel",
            "mozRTCPeerConnection",
        ] {
            if !Reflect::delete_property::<JsValue>(context.global.unchecked_ref(), &key.into())
                .unwrap_or(false)
            {
                let _ = set(&context.global, key, &JsValue::UNDEFINED);
            }
        }
        return Ok(());
    }
    let proto = prototype(&context.global, "RTCPeerConnection");
    if mode == crate::webrtc_rules::Mode::Real || !truth(&proto) {
        return Ok(());
    }
    let wrapped: JsValue = Reflect::construct::<fn() -> JsValue>(
        get(&context.global, "WeakMap").unchecked_ref(),
        &Array::new(),
    )?;
    let original = get(&proto, "addEventListener");
    let map = wrapped.clone();
    let function = context.wrap(
        &original,
        "addEventListener",
        move |target, receiver, args| {
            let callback = args.get(1);
            if args.get(0).as_string().as_deref() == Some("icecandidate") && callback.is_function()
            {
                let mut wrapped = method(&map, "get", std::slice::from_ref(&callback))?;
                if !truth(&wrapped) {
                    wrapped = listener(&callback);
                    method(&map, "set", &[callback, wrapped.clone()])?;
                }
                call(
                    &target,
                    &receiver,
                    &array(&[args.get(0), wrapped, args.get(2)]),
                )
            } else {
                call(&target, &receiver, &args)
            }
        },
    );
    set(&proto, "addEventListener", &function)?;
    let original = get(&proto, "removeEventListener");
    let function = context.wrap(
        &original,
        "removeEventListener",
        move |target, receiver, args| {
            if args.get(0).as_string().as_deref() == Some("icecandidate")
                && truth(&method(&wrapped, "has", &[args.get(1)])?)
            {
                call(
                    &target,
                    &receiver,
                    &array(&[
                        args.get(0),
                        method(&wrapped, "get", &[args.get(1)])?,
                        args.get(2),
                    ]),
                )
            } else {
                call(&target, &receiver, &args)
            }
        },
    );
    set(&proto, "removeEventListener", &function)?;
    let d = descriptor(&proto, "onicecandidate");
    let setter = get(&d, "set");
    if setter.is_function() {
        let handlers: JsValue = Reflect::construct::<fn() -> JsValue>(
            get(&context.global, "WeakMap").unchecked_ref(),
            &Array::new(),
        )?;
        let get_handlers = handlers.clone();
        let getter = proxy(&context.inert_target("get", 0), move |_, receiver, _| {
            let value = method(&get_handlers, "get", &[receiver])?;
            Ok(if truth(&value) { value } else { JsValue::NULL })
        });
        let setter = proxy(&setter, move |target, receiver, args| {
            let callback = args.get(0);
            method(&handlers, "set", &[receiver.clone(), callback.clone()])?;
            call(
                &target,
                &receiver,
                &array(&[if callback.is_function() {
                    listener(&callback)
                } else {
                    callback
                }]),
            )
        });
        define(
            &proto,
            "onicecandidate",
            &object(&[
                ("get", getter),
                ("set", setter),
                ("enumerable", get(&d, "enumerable")),
                ("configurable", true.into()),
            ]),
        )?;
    }
    for name in [
        "localDescription",
        "currentLocalDescription",
        "pendingLocalDescription",
    ] {
        let d = descriptor(&proto, name);
        let getter = get(&d, "get");
        if !getter.is_function() {
            continue;
        }
        let c = context.clone();
        let function = proxy(&getter, move |target, receiver, _| {
            description(&c, call(&target, &receiver, &Array::new())?)
        });
        define(
            &proto,
            name,
            &object(&[
                ("get", function),
                ("enumerable", get(&d, "enumerable")),
                ("configurable", true.into()),
            ]),
        )?;
    }
    for name in ["createOffer", "createAnswer"] {
        let original = get(&proto, name);
        if !original.is_function() {
            continue;
        }
        let function = context.wrap(&original, name, move |target, receiver, args| {
            let out = call(&target, &receiver, &args)?;
            if truth(&out) && get(&out, "then").is_function() {
                let then = callback(|desc| {
                    Ok(if truth(&desc) && truth(&get(&desc, "sdp")) {
                        object(&[
                            ("type", get(&desc, "type")),
                            ("sdp", scrub_sdp(get(&desc, "sdp"))),
                        ])
                    } else {
                        desc
                    })
                });
                method(&out, "then", &[then])
            } else {
                Ok(out)
            }
        });
        set(&proto, name, &function)?;
    }
    Ok(())
}
