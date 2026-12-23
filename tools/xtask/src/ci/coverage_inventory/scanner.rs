use super::*;

#[derive(Clone)]
pub(super) struct Declaration {
    pub(super) file: String,
    pub(super) mask: u8,
    pub(super) ignored: u8,
    pub(super) source: Option<String>,
}
#[derive(Clone, Copy)]
struct Location<'a> {
    crate_name: &'a str,
    target: &'a str,
    prefix: &'a [String],
    path: &'a Path,
}
struct Walk<'a> {
    location: Location<'a>,
    directory: &'a Path,
    mask: u8,
    depth: usize,
}
pub(super) struct Scanner<'a> {
    pub(super) root: &'a Path,
    pub(super) files: BTreeMap<PathBuf, Rc<syn::File>>,
    pub(super) declarations: BTreeMap<(String, String, String), Declaration>,
}
fn literal(expr: &Expr) -> Option<String> {
    if let Expr::Lit(value) = expr
        && let Lit::Str(text) = &value.lit
    {
        return Some(text.value());
    }
    if let Expr::Macro(value) = expr
        && value.mac.path.is_ident("concat")
    {
        let parts = Punctuated::<Expr, Token![,]>::parse_terminated
            .parse2(value.mac.tokens.clone())
            .ok()?;
        return parts
            .iter()
            .map(literal)
            .collect::<Option<Vec<_>>>()
            .map(|v| v.concat());
    }
    None
}
fn cfg(meta: &Meta, bit: u8) -> Result<bool> {
    match meta {
        Meta::Path(path) => Ok(if path.is_ident("unix") {
            bit & 3 != 0
        } else if path.is_ident("windows") {
            bit == 4
        } else {
            path.is_ident("test") || path.is_ident("debug_assertions")
        }),
        Meta::NameValue(value) => {
            let text = literal(&value.value).ok_or("Unsupported cfg value in maintained tests")?;
            let name = value
                .path
                .get_ident()
                .ok_or("Unsupported cfg path")?
                .to_string();
            Ok(match name.as_str() {
                "feature" => {
                    ["native-product", "native-browser", "test-support"].contains(&text.as_str())
                }
                "target_os" => {
                    text == match bit {
                        1 => "linux",
                        2 => "macos",
                        _ => "windows",
                    }
                }
                "target_family" => text == if bit == 4 { "windows" } else { "unix" },
                "target_env" => {
                    text == if bit == 4 {
                        "msvc"
                    } else if bit == 1 {
                        "gnu"
                    } else {
                        ""
                    }
                }
                "target_vendor" => {
                    text == if bit == 2 {
                        "apple"
                    } else if bit == 4 {
                        "pc"
                    } else {
                        "unknown"
                    }
                }
                "target_pointer_width" => text == "64",
                "target_endian" => text == "little",
                "target_arch" => text == std::env::consts::ARCH,
                "target_has_atomic" => ["8", "16", "32", "64", "ptr"].contains(&text.as_str()),
                "target_feature" | "target_abi" => false,
                _ => return fail(format!("Unreviewed test cfg key: {name}")),
            })
        }
        Meta::List(list) => {
            let args =
                Punctuated::<Meta, Token![,]>::parse_terminated.parse2(list.tokens.clone())?;
            let values = args
                .iter()
                .map(|m| cfg(m, bit))
                .collect::<Result<Vec<_>>>()?;
            if list.path.is_ident("all") {
                Ok(values.iter().all(|v| *v))
            } else if list.path.is_ident("any") {
                Ok(values.iter().any(|v| *v))
            } else if list.path.is_ident("not") && values.len() == 1 {
                Ok(!values[0])
            } else {
                fail("Unreviewed test cfg expression")
            }
        }
    }
}
fn attributes(attrs: &[Attribute], bit: u8) -> Result<(bool, bool)> {
    fn apply(meta: &Meta, bit: u8, enabled: &mut bool, ignored: &mut bool) -> Result<()> {
        if let Meta::List(list) = meta {
            if list.path.is_ident("cfg") {
                *enabled &= cfg(&syn::parse2(list.tokens.clone())?, bit)?;
            } else if list.path.is_ident("cfg_attr") {
                let args =
                    Punctuated::<Meta, Token![,]>::parse_terminated.parse2(list.tokens.clone())?;
                let mut args = args.iter();
                if cfg(args.next().ok_or("Empty cfg_attr")?, bit)? {
                    for attr in args {
                        apply(attr, bit, enabled, ignored)?;
                    }
                }
            }
        }
        if meta.path().is_ident("ignore") {
            *ignored = true;
        }
        Ok(())
    }
    let (mut enabled, mut ignored) = (true, false);
    for attr in attrs {
        apply(&attr.meta, bit, &mut enabled, &mut ignored)?;
    }
    Ok((enabled, ignored))
}
fn masks(attrs: &[Attribute]) -> Result<(u8, u8)> {
    let (mut enabled, mut ignored) = (0, 0);
    for bit in [1, 2, 4] {
        let (active, skip) = attributes(attrs, bit)?;
        if active {
            enabled |= bit;
            if skip {
                ignored |= bit;
            }
        }
    }
    Ok((enabled, ignored))
}
fn source_doc(attrs: &[Attribute]) -> Option<String> {
    attrs.iter().find_map(|attribute| {
        if let Meta::NameValue(value) = &attribute.meta
            && value.path.is_ident("doc")
            && let Some(text) = literal(&value.value)
        {
            let text = text.trim();
            if text.starts_with("tests/") && text.contains("::") {
                return Some(text.to_owned());
            }
        }
        None
    })
}
struct Single {
    name: syn::Ident,
    id: String,
}
impl Parse for Single {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let name = input.parse()?;
        input.parse::<Token![,]>()?;
        let expr = input.parse::<Expr>()?;
        let id = literal(&expr).ok_or_else(|| input.error("Source test ID must be a literal"))?;
        input.parse::<Token![,]>()?;
        input.parse::<syn::Block>()?;
        if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
        }
        Ok(Self { name, id })
    }
}
struct Matrix {
    rows: Vec<Single>,
}
impl Parse for Matrix {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let prefix = input.parse::<LitStr>()?.value();
        input.parse::<Token![,]>()?;
        input.parse::<syn::Ident>()?;
        input.parse::<Token![,]>()?;
        let contents;
        syn::bracketed!(contents in input);
        let mut rows = Vec::new();
        while !contents.is_empty() {
            let name = contents.parse()?;
            contents.parse::<Token![=>]>()?;
            let args;
            syn::parenthesized!(args in contents);
            let parameter = args.parse::<LitStr>()?.value();
            args.parse::<Token![,]>()?;
            args.parse::<Expr>()?;
            if args.peek(Token![,]) {
                args.parse::<Token![,]>()?;
            }
            if !args.is_empty() {
                return Err(args.error("Unexpected source matrix argument"));
            }
            rows.push(Single {
                name,
                id: format!("{prefix}[{parameter}]"),
            });
            if contents.peek(Token![,]) {
                contents.parse::<Token![,]>()?;
            }
        }
        if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
        }
        Ok(Self { rows })
    }
}
impl Scanner<'_> {
    fn file(&mut self, path: &Path) -> Result<Rc<syn::File>> {
        if let Some(file) = self.files.get(path) {
            return Ok(file.clone());
        }
        if !path.canonicalize()?.starts_with(self.root.canonicalize()?)
            || fs::symlink_metadata(path)?.file_type().is_symlink()
        {
            return fail("Test module leaves the repository");
        }
        let parsed = Rc::new(
            syn::parse_file(&fs::read_to_string(path)?).map_err(|error| {
                std::io::Error::other(format!(
                    "Native test source {}: {error}",
                    path.strip_prefix(self.root).unwrap_or(path).display()
                ))
            })?,
        );
        self.files.insert(path.into(), parsed.clone());
        Ok(parsed)
    }
    fn add(
        &mut self,
        location: Location<'_>,
        name: String,
        mask: u8,
        ignored: u8,
        source: Option<String>,
    ) -> Result<()> {
        let Location {
            crate_name,
            target,
            prefix,
            path: file,
        } = location;
        let mut names = prefix.to_vec();
        names.push(name);
        let name = names.join("::");
        let key = (crate_name.into(), target.into(), name);
        let declaration = Declaration {
            file: file
                .strip_prefix(self.root)?
                .to_string_lossy()
                .replace('\\', "/"),
            mask,
            ignored: ignored & mask,
            source,
        };
        if let Some(old) = self.declarations.get_mut(&key) {
            if old.mask & mask != 0 || old.source != declaration.source {
                return fail("Duplicate applicable Rust test declaration");
            }
            old.mask |= mask;
            old.ignored |= declaration.ignored;
        } else {
            self.declarations.insert(key, declaration);
        }
        Ok(())
    }
    fn items(&mut self, walk: Walk<'_>, items: &[Item]) -> Result<()> {
        let Walk {
            location,
            directory,
            mask: parent,
            depth,
        } = walk;
        let Location {
            crate_name,
            target,
            prefix,
            path,
        } = location;
        if depth > 64 {
            return fail("Test module graph is recursive or too deep");
        }
        for item in items {
            match item {
                Item::Fn(function) if function.attrs.iter().any(|a| a.path().is_ident("test")) => {
                    let (mask, ignored) = masks(&function.attrs)?;
                    self.add(
                        location,
                        function.sig.ident.to_string(),
                        parent & mask,
                        ignored,
                        source_doc(&function.attrs),
                    )?;
                }
                Item::Macro(item)
                    if item.mac.path.is_ident("source_test")
                        || item.mac.path.is_ident("original")
                        || item.mac.path.is_ident("source_cases") =>
                {
                    let (mask, ignored) = masks(&item.attrs)?;
                    let parsed = if item.mac.path.is_ident("source_cases") {
                        syn::parse2::<Matrix>(item.mac.tokens.clone()).map(|matrix| matrix.rows)
                    } else {
                        syn::parse2::<Single>(item.mac.tokens.clone()).map(|row| vec![row])
                    };
                    let rows = parsed.map_err(|error| {
                        std::io::Error::other(format!(
                            "Native source-case declaration {}: {error}",
                            path.strip_prefix(self.root).unwrap_or(path).display()
                        ))
                    })?;
                    for row in rows {
                        self.add(
                            location,
                            row.name.to_string(),
                            parent & mask,
                            ignored,
                            Some(row.id),
                        )?;
                    }
                }
                Item::Mod(module) => {
                    let (mask, _) = masks(&module.attrs)?;
                    let mask = parent & mask;
                    let mut nested = prefix.to_vec();
                    nested.push(module.ident.to_string());
                    if let Some((_, items)) = &module.content {
                        self.items(
                            Walk {
                                location: Location {
                                    crate_name,
                                    target,
                                    path,
                                    prefix: &nested,
                                },
                                directory: &directory.join(module.ident.to_string()),
                                mask,
                                depth: depth + 1,
                            },
                            items,
                        )?;
                    } else {
                        let selected = module
                            .attrs
                            .iter()
                            .find(|a| a.path().is_ident("path"))
                            .map(|attr| {
                                if let Meta::NameValue(value) = &attr.meta {
                                    literal(&value.value).ok_or("Module path is not literal")
                                } else {
                                    Err("Module path is malformed")
                                }
                            })
                            .transpose()?;
                        let child = if let Some(selected) = selected {
                            path.parent().ok_or("Module parent missing")?.join(selected)
                        } else {
                            let direct = directory.join(format!("{}.rs", module.ident));
                            if direct.exists() {
                                direct
                            } else {
                                directory.join(module.ident.to_string()).join("mod.rs")
                            }
                        };
                        if mask == 0 {
                            continue;
                        }
                        let file = self.file(&child)?;
                        let (file_mask, _) = masks(&file.attrs)?;
                        let directory = if child.file_name().is_some_and(|n| n == "mod.rs") {
                            child.parent().ok_or("Module parent missing")?.to_path_buf()
                        } else {
                            child.with_extension("")
                        };
                        self.items(
                            Walk {
                                location: Location {
                                    crate_name,
                                    target,
                                    path: &child,
                                    prefix: &nested,
                                },
                                directory: &directory,
                                mask: mask & file_mask,
                                depth: depth + 1,
                            },
                            &file.items,
                        )?;
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }
    pub(super) fn target(&mut self, crate_name: &str, target: &str, path: &Path) -> Result<()> {
        let file = self.file(path)?;
        let (mask, _) = masks(&file.attrs)?;
        self.items(
            Walk {
                location: Location {
                    crate_name,
                    target,
                    path,
                    prefix: &[],
                },
                directory: path.parent().ok_or("Target parent missing")?,
                mask,
                depth: 0,
            },
            &file.items,
        )
    }
}
