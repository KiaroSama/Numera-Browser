use super::*;

source_test!(
    a_bulk_patch_cannot_write_private_metadata,
    "tests/test_store_correctness.py::test_a_bulk_patch_cannot_write_private_metadata",
    {
        let temp = temp();
        let root = temp.path();
        let a = create(root, "a");
        let id = a["id"].as_str().expect("id");
        let (status, _body) = http(
            root,
            "POST",
            "/api/profiles/bulk",
            json!({"ids":[id],"patch":{"_trust":{"grade":"A"},"notes":"kept"}}),
        );
        assert_eq!(status, 200, "HTTP response status mismatch");
        let disk = raw(root, &format!("dashboard/{id}.json"));
        assert_ne!(disk["_trust"], json!({"grade":"A"}));
        assert_eq!(disk["notes"], "kept");
    }
);
source_test!(
    a_malformed_bulk_body_is_a_4xx_not_a_500_case_027,
    "tests/test_store_correctness.py::test_a_malformed_bulk_body_is_a_4xx_not_a_500[body0]",
    {
        let temp = temp();
        let root = temp.path();
        let (status, _body) = http(
            root,
            "POST",
            "/api/profiles/bulk",
            json!({"ids": "not-a-list", "patch": {}}),
        );
        assert!(
            [400, 422].contains(&status),
            "HTTP response status mismatch"
        );
    }
);
source_test!(
    a_malformed_bulk_body_is_a_4xx_not_a_500_case_028,
    "tests/test_store_correctness.py::test_a_malformed_bulk_body_is_a_4xx_not_a_500[body1]",
    {
        let temp = temp();
        let root = temp.path();
        let (status, _body) = http(
            root,
            "POST",
            "/api/profiles/bulk",
            json!({"ids": [1, 2], "patch": {}}),
        );
        assert!(
            [400, 422].contains(&status),
            "HTTP response status mismatch"
        );
    }
);
source_test!(
    a_malformed_bulk_body_is_a_4xx_not_a_500_case_029,
    "tests/test_store_correctness.py::test_a_malformed_bulk_body_is_a_4xx_not_a_500[body2]",
    {
        let temp = temp();
        let root = temp.path();
        let (status, _body) = http(
            root,
            "POST",
            "/api/profiles/bulk",
            json!({"ids": [], "patch": "not-an-object"}),
        );
        assert!(
            [400, 422].contains(&status),
            "HTTP response status mismatch"
        );
    }
);
source_test!(
    a_malformed_bulk_body_is_a_4xx_not_a_500_case_030,
    "tests/test_store_correctness.py::test_a_malformed_bulk_body_is_a_4xx_not_a_500[body3]",
    {
        let temp = temp();
        let root = temp.path();
        let (status, _body) = http(
            root,
            "POST",
            "/api/profiles/bulk",
            json!({"ids": [], "patch": 5}),
        );
        assert!(
            [400, 422].contains(&status),
            "HTTP response status mismatch"
        );
    }
);
source_test!(
    a_malformed_batch_body_is_a_4xx_not_a_500_case_031,
    "tests/test_store_correctness.py::test_a_malformed_batch_body_is_a_4xx_not_a_500[body0]",
    {
        let temp = temp();
        let root = temp.path();
        let (status, _body) = http(
            root,
            "POST",
            "/api/profiles/batch",
            json!({"profiles": "not-a-list"}),
        );
        assert!(
            [400, 422].contains(&status),
            "HTTP response status mismatch"
        );
    }
);
source_test!(
    a_malformed_batch_body_is_a_4xx_not_a_500_case_032,
    "tests/test_store_correctness.py::test_a_malformed_batch_body_is_a_4xx_not_a_500[body1]",
    {
        let temp = temp();
        let root = temp.path();
        let (status, _body) = http(
            root,
            "POST",
            "/api/profiles/batch",
            json!({"profiles": [1, 2]}),
        );
        assert!(
            [400, 422].contains(&status),
            "HTTP response status mismatch"
        );
    }
);
source_test!(
    a_malformed_batch_body_is_a_4xx_not_a_500_case_033,
    "tests/test_store_correctness.py::test_a_malformed_batch_body_is_a_4xx_not_a_500[body2]",
    {
        let temp = temp();
        let root = temp.path();
        let (status, _body) = http(
            root,
            "POST",
            "/api/profiles/batch",
            json!({"profiles": [{"name": "ok"}, "not-an-object"]}),
        );
        assert!(
            [400, 422].contains(&status),
            "HTTP response status mismatch"
        );
    }
);
source_test!(
    a_minimal_create_uses_the_default_without_rewriting_it,
    "tests/test_store_correctness.py::test_a_minimal_create_uses_the_default_without_rewriting_it",
    {
        let temp = temp();
        let root = temp.path();
        assert_eq!(
            http(
                root,
                "PUT",
                "/api/config",
                json!({"default_engine":"camoufox"})
            )
            .0,
            200
        );
        let (status, _body) = http(
            root,
            "POST",
            "/api/profiles",
            json!({"name":"no engine named"}),
        );
        assert_eq!(status, 200, "HTTP response status mismatch");
        assert_eq!(
            http(root, "GET", "/api/config", Value::Null).1["default_engine"],
            "camoufox"
        );
    }
);
source_test!(
    a_real_choice_does_move_the_default,
    "tests/test_store_correctness.py::test_a_real_choice_does_move_the_default",
    {
        let temp = temp();
        let root = temp.path();
        assert_eq!(
            http(
                root,
                "PUT",
                "/api/config",
                json!({"default_engine":"camoufox"})
            )
            .0,
            200
        );
        let (status, _body) = http(
            root,
            "POST",
            "/api/profiles",
            json!({"name":"a","engine":"playwright"}),
        );
        assert_eq!(status, 200, "HTTP response status mismatch");
        assert_eq!(
            http(root, "GET", "/api/config", Value::Null).1["default_engine"],
            "playwright"
        );
    }
);
source_test!(
    a_bulk_patch_cannot_rewrite_an_id,
    "tests/test_store_correctness.py::test_a_bulk_patch_cannot_rewrite_an_id",
    {
        let temp = temp();
        let root = temp.path();
        let a = create(root, "a");
        let id = a["id"].as_str().expect("id");
        let (status, _body) = http(
            root,
            "POST",
            "/api/profiles/bulk",
            json!({"ids":[id],"patch":{"id":"hijacked"}}),
        );
        assert_eq!(status, 200, "HTTP response status mismatch");
        assert!(root.join(format!("dashboard/{id}.json")).is_file());
        assert!(!root.join("dashboard/hijacked.json").exists());
        assert_eq!(raw(root, &format!("dashboard/{id}.json"))["id"], id);
    }
);
source_test!(
    a_bulk_patch_cannot_break_a_list_field,
    "tests/test_store_correctness.py::test_a_bulk_patch_cannot_break_a_list_field",
    {
        let temp = temp();
        let root = temp.path();
        let a = create(root, "a");
        let id = a["id"].as_str().expect("id");
        let (status, _body) = http(
            root,
            "POST",
            "/api/profiles/bulk",
            json!({"ids":[id],"patch":{"tags":"not-a-list"}}),
        );
        assert!(
            [400, 422].contains(&status),
            "HTTP response status mismatch"
        );
        assert!(raw(root, &format!("dashboard/{id}.json"))["tags"].is_array());
    }
);
source_test!(
    a_malformed_batch_writes_nothing_at_all,
    "tests/test_store_correctness.py::test_a_malformed_batch_writes_nothing_at_all",
    {
        let temp = temp();
        let root = temp.path();
        let before = http(root, "GET", "/api/profiles", Value::Null).1;
        let (status, _body) = http(
            root,
            "POST",
            "/api/profiles/batch",
            json!({"profiles":[{"name":"fine"},{"name":12345}]}),
        );
        assert!(
            [400, 422].contains(&status),
            "HTTP response status mismatch"
        );
        assert_eq!(http(root, "GET", "/api/profiles", Value::Null).1, before);
    }
);
source_test!(
    a_batch_cannot_carry_its_own_ids,
    "tests/test_store_correctness.py::test_a_batch_cannot_carry_its_own_ids",
    {
        let temp = temp();
        let root = temp.path();
        let (status, _body) = http(
            root,
            "POST",
            "/api/profiles/batch",
            json!({"profiles":[{"name":"a","id":"chosen-by-client"}]}),
        );
        if status < 400 {
            assert_eq!(status, 200, "HTTP response status mismatch");
            assert!(
                http(root, "GET", "/api/profiles", Value::Null)
                    .1
                    .as_array()
                    .expect("rows")
                    .iter()
                    .all(|p| p["id"] != "chosen-by-client")
            );
        } else {
            assert!(
                [400, 422].contains(&status),
                "HTTP response status mismatch"
            );
        }
    }
);
source_test!(
    a_valid_batch_still_works,
    "tests/test_store_correctness.py::test_a_valid_batch_still_works",
    {
        let temp = temp();
        let root = temp.path();
        let (status, _body) = http(
            root,
            "POST",
            "/api/profiles/batch",
            json!({"profiles":[{"name":"one"},{"name":"two"}]}),
        );
        assert_eq!(status, 200, "HTTP response status mismatch");
        let rows = http(root, "GET", "/api/profiles", Value::Null).1;
        let names = rows
            .as_array()
            .expect("rows")
            .iter()
            .map(|p| p["name"].as_str().expect("name"))
            .collect::<BTreeSet<_>>();
        assert!(names.contains("one") && names.contains("two"));
    }
);
source_test!(
    two_concurrent_pool_updates_both_survive,
    "tests/test_store_correctness.py::test_two_concurrent_pool_updates_both_survive",
    {
        let temp = temp();
        let root = temp.path();
        let entries = pool(root)
            .add_many(
                (0..2)
                    .map(|i| json!({"type":"HTTP","host":format!("10.1.0.{i}"),"port":"8080"}))
                    .collect(),
            )
            .expect("pool entries");
        let ready = Arc::new(Barrier::new(2));
        let mut workers = Vec::new();
        for (i, entry) in entries.iter().cloned().enumerate() {
            let root = root.to_owned();
            let ready = ready.clone();
            workers.push(thread::spawn(move || {
                pool(&root).list().expect("stale read");
                ready.wait();
                pool(&root)
                    .update(
                        entry["id"].as_str().expect("id"),
                        json!({"status":if 2==2&&i==1{"failed"}else{"ok"},"note":entry["host"]})
                            .as_object()
                            .expect("patch")
                            .clone(),
                    )
                    .expect("update");
            }));
        }
        for worker in workers {
            worker.join().expect("writer");
        }
        let final_rows = pool(root).list().expect("final pool");
        assert_eq!(final_rows.len(), 2);
        for (i, entry) in entries.iter().enumerate() {
            let row = final_rows
                .iter()
                .find(|r| r["id"] == entry["id"])
                .expect("survived");
            assert_eq!(
                row["status"],
                if 2 == 2 && i == 1 { "failed" } else { "ok" }
            );
        }
    }
);
source_test!(
    eight_concurrent_updates_all_persist,
    "tests/test_store_correctness.py::test_eight_concurrent_updates_all_persist",
    {
        let temp = temp();
        let root = temp.path();
        let entries = pool(root)
            .add_many(
                (0..8)
                    .map(|i| json!({"type":"HTTP","host":format!("10.1.0.{i}"),"port":"8080"}))
                    .collect(),
            )
            .expect("pool entries");
        let ready = Arc::new(Barrier::new(8));
        let mut workers = Vec::new();
        for (i, entry) in entries.iter().cloned().enumerate() {
            let root = root.to_owned();
            let ready = ready.clone();
            workers.push(thread::spawn(move || {
                pool(&root).list().expect("stale read");
                ready.wait();
                pool(&root)
                    .update(
                        entry["id"].as_str().expect("id"),
                        json!({"status":if 8==2&&i==1{"failed"}else{"ok"},"note":entry["host"]})
                            .as_object()
                            .expect("patch")
                            .clone(),
                    )
                    .expect("update");
            }));
        }
        for worker in workers {
            worker.join().expect("writer");
        }
        let final_rows = pool(root).list().expect("final pool");
        assert_eq!(final_rows.len(), 8);
        for (i, entry) in entries.iter().enumerate() {
            let row = final_rows
                .iter()
                .find(|r| r["id"] == entry["id"])
                .expect("survived");
            assert_eq!(
                row["status"],
                if 8 == 2 && i == 1 { "failed" } else { "ok" }
            );
        }
    }
);
source_test!(
    a_failed_write_leaves_the_previous_file_intact,
    "tests/test_store_correctness.py::test_a_failed_write_leaves_the_previous_file_intact",
    {
        let temp = temp();
        let root = temp.path();
        pool(root)
            .add_many(vec![json!({"type":"HTTP","host":"10.2.0.1","port":"8080"})])
            .expect("first");
        let before = fs::read(root.join("proxies.json")).expect("before");
        let result =
            testing::with_observer(error_at("before-atomic-write", "proxies.json", 28), || {
                pool(root).add_many(vec![json!({"type":"HTTP","host":"10.2.0.2","port":"8080"})])
            });
        assert!(result.is_err());
        assert_eq!(fs::read(root.join("proxies.json")).expect("after"), before);
        assert_eq!(pool(root).list().expect("pool").len(), 1);
    }
);
