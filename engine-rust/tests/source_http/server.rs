use super::*;
source_test!(
    creation_default_engine_test_a_minimal_create_uses_the_saved_default_camoufox_ea5121,
    "tests/test_creation_default_engine.py::test_a_minimal_create_uses_the_saved_default[camoufox]",
    {
        let t = fresh();
        let root = t.path();
        let h = Http::new(root);
        let cfg = ConfigStore::new(root.to_owned());
        cfg.set_default_engine(json!("camoufox"))?;
        let made = h.post("/api/profiles", json!({"name":"minimal"}), None);
        assert_eq!(made.status, 200, "{}", made.text());
        assert_eq!(made.body["engine"], "camoufox");
        let id = text(&made.body, "id");
        for side in ["dashboard", "profiles"] {
            assert_eq!(
                read(root.join(side).join(format!("{id}.json")))["engine"],
                "camoufox"
            );
        }
        Ok(())
    }
);
source_test!(
    creation_default_engine_test_a_minimal_create_uses_the_saved_default_patchright_e36e57,
    "tests/test_creation_default_engine.py::test_a_minimal_create_uses_the_saved_default[patchright]",
    {
        let t = fresh();
        let root = t.path();
        let h = Http::new(root);
        let cfg = ConfigStore::new(root.to_owned());
        cfg.set_default_engine(json!("patchright"))?;
        let made = h.post("/api/profiles", json!({"name":"minimal"}), None);
        assert_eq!(made.status, 200, "{}", made.text());
        assert_eq!(made.body["engine"], "patchright");
        let id = text(&made.body, "id");
        for side in ["dashboard", "profiles"] {
            assert_eq!(
                read(root.join(side).join(format!("{id}.json")))["engine"],
                "patchright"
            );
        }
        Ok(())
    }
);
source_test!(
    creation_default_engine_test_a_minimal_create_uses_the_saved_default_cloak_145575,
    "tests/test_creation_default_engine.py::test_a_minimal_create_uses_the_saved_default[cloak]",
    {
        let t = fresh();
        let root = t.path();
        let h = Http::new(root);
        let cfg = ConfigStore::new(root.to_owned());
        cfg.set_default_engine(json!("cloak"))?;
        let made = h.post("/api/profiles", json!({"name":"minimal"}), None);
        assert_eq!(made.status, 200, "{}", made.text());
        assert_eq!(made.body["engine"], "cloak");
        let id = text(&made.body, "id");
        for side in ["dashboard", "profiles"] {
            assert_eq!(
                read(root.join(side).join(format!("{id}.json")))["engine"],
                "cloak"
            );
        }
        Ok(())
    }
);
source_test!(
    creation_default_engine_test_an_explicit_null_engine_is_the_same_as_omitting_it_camoufox_9f03e4,
    "tests/test_creation_default_engine.py::test_an_explicit_null_engine_is_the_same_as_omitting_it[camoufox]",
    {
        let t = fresh();
        let root = t.path();
        let h = Http::new(root);
        let cfg = ConfigStore::new(root.to_owned());
        cfg.set_default_engine(json!("camoufox"))?;
        let made = h.post(
            "/api/profiles",
            json!({"name":"minimal","engine":null}),
            None,
        );
        assert_eq!(made.status, 200, "{}", made.text());
        assert_eq!(made.body["engine"], "camoufox");
        let id = text(&made.body, "id");
        for side in ["dashboard", "profiles"] {
            assert_eq!(
                read(root.join(side).join(format!("{id}.json")))["engine"],
                "camoufox"
            );
        }
        Ok(())
    }
);
source_test!(creation_default_engine_test_an_explicit_null_engine_is_the_same_as_omitting_it_patchright_3dfda0,"tests/test_creation_default_engine.py::test_an_explicit_null_engine_is_the_same_as_omitting_it[patchright]",{
let t=fresh();let root=t.path();let h=Http::new(root);
let cfg=ConfigStore::new(root.to_owned());cfg.set_default_engine(json!("patchright"))?;let made=h.post("/api/profiles",json!({"name":"minimal","engine":null}),None);assert_eq!(made.status,200,"{}",made.text());assert_eq!(made.body["engine"],"patchright");let id=text(&made.body,"id");for side in ["dashboard","profiles"]{assert_eq!(read(root.join(side).join(format!("{id}.json")))["engine"],"patchright");}
Ok(())
});
source_test!(
    creation_default_engine_test_an_explicit_null_engine_is_the_same_as_omitting_it_cloak_a70bf3,
    "tests/test_creation_default_engine.py::test_an_explicit_null_engine_is_the_same_as_omitting_it[cloak]",
    {
        let t = fresh();
        let root = t.path();
        let h = Http::new(root);
        let cfg = ConfigStore::new(root.to_owned());
        cfg.set_default_engine(json!("cloak"))?;
        let made = h.post(
            "/api/profiles",
            json!({"name":"minimal","engine":null}),
            None,
        );
        assert_eq!(made.status, 200, "{}", made.text());
        assert_eq!(made.body["engine"], "cloak");
        let id = text(&made.body, "id");
        for side in ["dashboard", "profiles"] {
            assert_eq!(
                read(root.join(side).join(format!("{id}.json")))["engine"],
                "cloak"
            );
        }
        Ok(())
    }
);
source_test!(
    creation_default_engine_test_a_minimal_batch_entry_uses_the_saved_default_camoufox_6e0a25,
    "tests/test_creation_default_engine.py::test_a_minimal_batch_entry_uses_the_saved_default[camoufox]",
    {
        let t = fresh();
        let root = t.path();
        let h = Http::new(root);
        let cfg = ConfigStore::new(root.to_owned());
        cfg.set_default_engine(json!("camoufox"))?;
        let r = h.post(
            "/api/profiles/batch",
            json!({"profiles":[{"name":"one"},{"name":"two"}]}),
            None,
        );
        assert_eq!(r.status, 200, "{}", r.text());
        for id in r.body["ids"].as_array().expect("ids") {
            let id = id.as_str().expect("id");
            for side in ["dashboard", "profiles"] {
                assert_eq!(
                    read(root.join(side).join(format!("{id}.json")))["engine"],
                    "camoufox"
                );
            }
        }
        Ok(())
    }
);
source_test!(
    creation_default_engine_test_a_minimal_batch_entry_uses_the_saved_default_patchright_96436e,
    "tests/test_creation_default_engine.py::test_a_minimal_batch_entry_uses_the_saved_default[patchright]",
    {
        let t = fresh();
        let root = t.path();
        let h = Http::new(root);
        let cfg = ConfigStore::new(root.to_owned());
        cfg.set_default_engine(json!("patchright"))?;
        let r = h.post(
            "/api/profiles/batch",
            json!({"profiles":[{"name":"one"},{"name":"two"}]}),
            None,
        );
        assert_eq!(r.status, 200, "{}", r.text());
        for id in r.body["ids"].as_array().expect("ids") {
            let id = id.as_str().expect("id");
            for side in ["dashboard", "profiles"] {
                assert_eq!(
                    read(root.join(side).join(format!("{id}.json")))["engine"],
                    "patchright"
                );
            }
        }
        Ok(())
    }
);
source_test!(
    creation_default_engine_test_a_minimal_batch_entry_uses_the_saved_default_cloak_093f7e,
    "tests/test_creation_default_engine.py::test_a_minimal_batch_entry_uses_the_saved_default[cloak]",
    {
        let t = fresh();
        let root = t.path();
        let h = Http::new(root);
        let cfg = ConfigStore::new(root.to_owned());
        cfg.set_default_engine(json!("cloak"))?;
        let r = h.post(
            "/api/profiles/batch",
            json!({"profiles":[{"name":"one"},{"name":"two"}]}),
            None,
        );
        assert_eq!(r.status, 200, "{}", r.text());
        for id in r.body["ids"].as_array().expect("ids") {
            let id = id.as_str().expect("id");
            for side in ["dashboard", "profiles"] {
                assert_eq!(
                    read(root.join(side).join(format!("{id}.json")))["engine"],
                    "cloak"
                );
            }
        }
        Ok(())
    }
);
source_test!(
    creation_default_engine_test_a_mixed_batch_keeps_each_entry_s_own_answer,
    "tests/test_creation_default_engine.py::test_a_mixed_batch_keeps_each_entry_s_own_answer",
    {
        let t = fresh();
        let root = t.path();
        let h = Http::new(root);
        let cfg = ConfigStore::new(root.to_owned());
        cfg.set_default_engine(json!("camoufox"))?;
        let r=h.post("/api/profiles/batch",json!({"profiles":[{"name":"implicit-first"},{"name":"explicit","engine":"playwright"},{"name":"implicit-last"}]}),None);
        assert_eq!(r.status, 200);
        for row in h.get("/api/profiles", None).body.as_array().expect("rows") {
            assert_eq!(
                row["engine"],
                if row["name"] == "explicit" {
                    "playwright"
                } else {
                    "camoufox"
                }
            );
        }
        Ok(())
    }
);
source_test!(
    creation_default_engine_test_an_explicit_engine_still_wins_over_the_default,
    "tests/test_creation_default_engine.py::test_an_explicit_engine_still_wins_over_the_default",
    {
        let t = fresh();
        let root = t.path();
        let h = Http::new(root);
        let cfg = ConfigStore::new(root.to_owned());
        cfg.set_default_engine(json!("camoufox"))?;
        let p = h.create("a");
        assert_eq!(p["engine"], "playwright");
        assert_eq!(
            read(
                root.join("dashboard")
                    .join(format!("{}.json", text(&p, "id")))
            )["engine"],
            "playwright"
        );
        Ok(())
    }
);
source_test!(
    creation_default_engine_test_a_create_that_names_no_engine_leaves_the_default_alone,
    "tests/test_creation_default_engine.py::test_a_create_that_names_no_engine_leaves_the_default_alone",
    {
        let t = fresh();
        let root = t.path();
        let h = Http::new(root);
        let cfg = ConfigStore::new(root.to_owned());
        cfg.set_default_engine(json!("camoufox"))?;
        assert_eq!(
            h.post("/api/profiles", json!({"name":"minimal"}), None)
                .status,
            200
        );
        assert_eq!(cfg.default_engine(&BTreeMap::new())?, "camoufox");
        Ok(())
    }
);
source_test!(
    creation_default_engine_test_a_create_that_names_an_engine_still_updates_the_default,
    "tests/test_creation_default_engine.py::test_a_create_that_names_an_engine_still_updates_the_default",
    {
        let t = fresh();
        let root = t.path();
        let h = Http::new(root);
        let cfg = ConfigStore::new(root.to_owned());
        cfg.set_default_engine(json!("camoufox"))?;
        h.create("a");
        assert_eq!(cfg.default_engine(&BTreeMap::new())?, "playwright");
        Ok(())
    }
);
source_test!(
    creation_default_engine_test_a_batch_that_names_no_engine_leaves_the_default_alone,
    "tests/test_creation_default_engine.py::test_a_batch_that_names_no_engine_leaves_the_default_alone",
    {
        let t = fresh();
        let root = t.path();
        let h = Http::new(root);
        let cfg = ConfigStore::new(root.to_owned());
        cfg.set_default_engine(json!("camoufox"))?;
        assert_eq!(
            h.post(
                "/api/profiles/batch",
                json!({"profiles":[{"name":"one"},{"name":"two"}]}),
                None
            )
            .status,
            200
        );
        assert_eq!(cfg.default_engine(&BTreeMap::new())?, "camoufox");
        Ok(())
    }
);
source_test!(
    creation_default_engine_test_a_rename_does_not_move_an_existing_profile_to_the_default,
    "tests/test_creation_default_engine.py::test_a_rename_does_not_move_an_existing_profile_to_the_default",
    {
        let t = fresh();
        let root = t.path();
        let h = Http::new(root);
        let p = h.create("a");
        let cfg = ConfigStore::new(root.to_owned());
        cfg.set_default_engine(json!("camoufox"))?;
        let r = h.put(
            &format!("/api/profiles/{}", text(&p, "id")),
            json!({"name":"renamed"}),
        );
        assert_eq!(r.status, 200);
        assert_eq!(r.body["engine"], "playwright");
        assert_eq!(
            read(
                root.join("dashboard")
                    .join(format!("{}.json", text(&p, "id")))
            )["engine"],
            "playwright"
        );
        Ok(())
    }
);
source_test!(
    creation_default_engine_test_an_unrelated_bulk_edit_does_not_re_engine_the_selection,
    "tests/test_creation_default_engine.py::test_an_unrelated_bulk_edit_does_not_re_engine_the_selection",
    {
        let t = fresh();
        let root = t.path();
        let h = Http::new(root);
        let a = h.create("a");
        let b = h.create("b");
        let cfg = ConfigStore::new(root.to_owned());
        cfg.set_default_engine(json!("camoufox"))?;
        let r = h.post(
            "/api/profiles/bulk",
            json!({"ids":[a["id"],b["id"]],"patch":{"addTags":["x"]}}),
            None,
        );
        assert_eq!(r.status, 200);
        for row in r.body.as_array().expect("rows") {
            assert_eq!(row["engine"], "playwright");
        }
        Ok(())
    }
);
source_test!(
    creation_default_engine_test_an_update_that_names_an_engine_still_changes_it,
    "tests/test_creation_default_engine.py::test_an_update_that_names_an_engine_still_changes_it",
    {
        let t = fresh();
        let root = t.path();
        let h = Http::new(root);
        let p = h.create("a");
        let r = h.put(
            &format!("/api/profiles/{}", text(&p, "id")),
            json!({"engine":"camoufox"}),
        );
        assert_eq!(r.status, 200);
        assert_eq!(
            read(
                root.join("dashboard")
                    .join(format!("{}.json", text(&p, "id")))
            )["engine"],
            "camoufox"
        );
        Ok(())
    }
);
source_test!(
    default_engine_test_renaming_a_profile_does_not_change_the_default,
    "tests/test_default_engine.py::test_renaming_a_profile_does_not_change_the_default",
    {
        let t = fresh();
        let root = t.path();
        let h = Http::new(root);
        let p = h.create("a");
        let cfg = ConfigStore::new(root.to_owned());
        cfg.set_default_engine(json!("camoufox"))?;
        assert_eq!(
            h.put(
                &format!("/api/profiles/{}", text(&p, "id")),
                json!({"name":"renamed"})
            )
            .status,
            200
        );
        assert_eq!(cfg.default_engine(&BTreeMap::new())?, "camoufox");
        Ok(())
    }
);
source_test!(
    default_engine_test_an_explicit_engine_change_does_update_the_default,
    "tests/test_default_engine.py::test_an_explicit_engine_change_does_update_the_default",
    {
        let t = fresh();
        let root = t.path();
        let h = Http::new(root);
        let p = h
            .post(
                "/api/profiles",
                json!({"name":"a","engine":"camoufox"}),
                None,
            )
            .body;
        let cfg = ConfigStore::new(root.to_owned());
        cfg.set_default_engine(json!("camoufox"))?;
        assert_eq!(
            h.put(
                &format!("/api/profiles/{}", text(&p, "id")),
                json!({"name":"a","engine":"playwright"})
            )
            .status,
            200
        );
        assert_eq!(cfg.default_engine(&BTreeMap::new())?, "playwright");
        Ok(())
    }
);
source_test!(
    default_engine_test_resaving_the_same_engine_is_not_a_change,
    "tests/test_default_engine.py::test_resaving_the_same_engine_is_not_a_change",
    {
        let t = fresh();
        let root = t.path();
        let h = Http::new(root);
        let p = h.create("a");
        let cfg = ConfigStore::new(root.to_owned());
        cfg.set_default_engine(json!("camoufox"))?;
        assert_eq!(
            h.put(
                &format!("/api/profiles/{}", text(&p, "id")),
                json!({"name":"a","engine":"playwright"})
            )
            .status,
            200
        );
        assert_eq!(cfg.default_engine(&BTreeMap::new())?, "camoufox");
        Ok(())
    }
);
source_test!(
    default_engine_test_a_tag_only_bulk_edit_does_not_change_the_default,
    "tests/test_default_engine.py::test_a_tag_only_bulk_edit_does_not_change_the_default",
    {
        let t = fresh();
        let root = t.path();
        let h = Http::new(root);
        let a = h.create("a");
        let b = h.create("b");
        let cfg = ConfigStore::new(root.to_owned());
        cfg.set_default_engine(json!("camoufox"))?;
        assert_eq!(
            h.post(
                "/api/profiles/bulk",
                json!({"ids":[a["id"],b["id"]],"patch":{"addTags":["x"]}}),
                None
            )
            .status,
            200
        );
        assert_eq!(cfg.default_engine(&BTreeMap::new())?, "camoufox");
        Ok(())
    }
);
source_test!(
    default_engine_test_a_bulk_patch_that_names_an_engine_still_updates_it,
    "tests/test_default_engine.py::test_a_bulk_patch_that_names_an_engine_still_updates_it",
    {
        let t = fresh();
        let root = t.path();
        let h = Http::new(root);
        let a = h.create("a");
        let cfg = ConfigStore::new(root.to_owned());
        cfg.set_default_engine(json!("camoufox"))?;
        assert_eq!(
            h.post(
                "/api/profiles/bulk",
                json!({"ids":[a["id"]],"patch":{"engine":"playwright"}}),
                None
            )
            .status,
            200
        );
        assert_eq!(cfg.default_engine(&BTreeMap::new())?, "playwright");
        Ok(())
    }
);
source_test!(
    default_engine_test_an_auto_filled_batch_entry_cannot_override_an_explicit_one,
    "tests/test_default_engine.py::test_an_auto_filled_batch_entry_cannot_override_an_explicit_one",
    {
        let t = fresh();
        let root = t.path();
        let h = Http::new(root);
        let cfg = ConfigStore::new(root.to_owned());
        cfg.set_default_engine(json!("camoufox"))?;
        assert_eq!(
            h.post(
                "/api/profiles/batch",
                json!({"profiles":[{"name":"one","engine":"playwright"},{"name":"two"}]}),
                None
            )
            .status,
            200
        );
        assert_eq!(cfg.default_engine(&BTreeMap::new())?, "playwright");
        Ok(())
    }
);
source_test!(
    default_engine_test_a_batch_that_names_no_engine_leaves_the_default_alone,
    "tests/test_default_engine.py::test_a_batch_that_names_no_engine_leaves_the_default_alone",
    {
        let t = fresh();
        let root = t.path();
        let h = Http::new(root);
        let cfg = ConfigStore::new(root.to_owned());
        cfg.set_default_engine(json!("camoufox"))?;
        assert_eq!(
            h.post(
                "/api/profiles/batch",
                json!({"profiles":[{"name":"one"},{"name":"two"}]}),
                None
            )
            .status,
            200
        );
        assert_eq!(cfg.default_engine(&BTreeMap::new())?, "camoufox");
        Ok(())
    }
);

#[path = "server/api_and_conversion.rs"]
mod api_and_conversion;
