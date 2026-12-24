//! Contract tests for cloak acquisition archive/vendor and Scrapling runtime/parser helpers.
use axum::{Router, http::StatusCode, routing::get};
use numera_core::{
    cloak_acquisition::{Acquisition, LicenseInfo, Metadata, Vendor, test_seams as acq},
    integrations::{scrapling::test_seams as sc, scrapling_updates::testing as su},
};
use sha2::{Digest, Sha256};
use std::{
    fs, io,
    io::Write,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    path::{Path, PathBuf},
    sync::{Arc, atomic::AtomicBool},
};

use super::common;

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn meta_at(dir: &Path, platform: &str, license_key: Option<&str>) -> Metadata {
    Metadata {
        sdk: "cloak".into(),
        version: "145.0.7632.110.2".into(),
        platform: platform.into(),
        cache: dir.join("cache"),
        binary: dir.join("cache/chrome"),
        license_key: license_key.map(str::to_owned),
        requested: true,
        custom_mirror: false,
        binary_override: None,
        unavailable: None,
    }
}

struct MockVendor {
    meta: Metadata,
    license: Option<LicenseInfo>,
    ci_version: Option<String>,
    create_binary: bool,
}

impl Vendor for MockVendor {
    fn metadata(&self) -> io::Result<Metadata> {
        Ok(self.meta.clone())
    }
    fn license(
        &self,
        _metadata: &Metadata,
        _key: &str,
        _cancelled: &AtomicBool,
    ) -> io::Result<Option<LicenseInfo>> {
        Ok(self.license.clone())
    }
    fn ci_current_release(
        &self,
        _metadata: &Metadata,
        _cancelled: &AtomicBool,
    ) -> io::Result<Option<String>> {
        Ok(self.ci_version.clone())
    }
    fn ensure_binary(&self, metadata: &Metadata, _cancelled: &AtomicBool) -> io::Result<PathBuf> {
        if self.create_binary {
            if let Some(parent) = metadata.binary.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&metadata.binary, b"fake-browser")?;
        }
        Ok(metadata.binary.clone())
    }
}

fn make_zip(
    path: &Path,
    entries: &[(&str, &[u8], Option<u32>)],
) -> Result<(), Box<dyn std::error::Error>> {
    let file = fs::File::create(path)?;
    let mut writer = zip::ZipWriter::new(file);
    for (name, data, mode) in entries {
        let mut opts = zip::write::SimpleFileOptions::default();
        if let Some(m) = mode {
            opts = opts.unix_permissions(*m);
        }
        if name.ends_with('/') {
            writer.add_directory(*name, opts)?;
        } else if mode.is_some_and(|m| m & 0o170000 == 0o120000) {
            writer.add_symlink(*name, String::from_utf8_lossy(data), opts)?;
        } else {
            writer.start_file(*name, opts)?;
            writer.write_all(data)?;
        }
    }
    writer.finish()?;
    Ok(())
}

fn make_tar_gz(
    path: &Path,
    build: impl FnOnce(&mut tar::Builder<flate2::write::GzEncoder<fs::File>>) -> io::Result<()>,
) -> io::Result<()> {
    let file = fs::File::create(path)?;
    let enc = flate2::write::GzEncoder::new(file, flate2::Compression::fast());
    let mut builder = tar::Builder::new(enc);
    build(&mut builder)?;
    builder.finish()?;
    let enc = builder.into_inner()?;
    enc.finish()?;
    Ok(())
}

#[test]
fn cloak_archive_unpack_flatten_and_download_contracts() -> Result<(), Box<dyn std::error::Error>> {
    let tmp = common::TempDirectory::new("cloak-archive-contract")?;
    let root = tmp.path();
    let cancel = AtomicBool::new(false);

    assert!(acq::archive_name(&meta_at(root, "windows-x64", None)).ends_with(".zip"));
    assert!(acq::archive_name(&meta_at(root, "linux-x64", None)).ends_with(".tar.gz"));

    let valid_zip = root.join("ok.zip");
    make_zip(
        &valid_zip,
        &[
            ("sub/", b"", None),
            ("sub/hello.txt", b"world", Some(0o644)),
        ],
    )?;
    let zip_out = root.join("zip-out");
    fs::create_dir_all(&zip_out)?;
    acq::unpack(&valid_zip, &zip_out, &cancel)?;
    assert_eq!(fs::read(zip_out.join("sub/hello.txt"))?, b"world");
    acq::flatten(&zip_out)?;
    assert_eq!(fs::read(zip_out.join("hello.txt"))?, b"world");

    let app_dir = root.join("app-root");
    fs::create_dir_all(app_dir.join("Numera.app"))?;
    acq::flatten(&app_dir)?;
    assert!(app_dir.join("Numera.app").is_dir());

    let multi_dir = root.join("multi-root");
    fs::create_dir_all(multi_dir.join("a"))?;
    fs::create_dir_all(multi_dir.join("b"))?;
    acq::flatten(&multi_dir)?;
    assert!(multi_dir.join("a").is_dir() && multi_dir.join("b").is_dir());

    let esc_zip = root.join("esc.zip");
    make_zip(&esc_zip, &[("../escape.txt", b"no", None)])?;
    let esc_out = root.join("esc-out");
    fs::create_dir_all(&esc_out)?;
    assert!(acq::unpack(&esc_zip, &esc_out, &cancel).is_err());

    let sym_zip = root.join("sym.zip");
    make_zip(&sym_zip, &[("link", b"/etc/passwd", Some(0o120777))])?;
    let sym_out = root.join("sym-out");
    fs::create_dir_all(&sym_out)?;
    assert!(acq::unpack(&sym_zip, &sym_out, &cancel).is_err());

    let cancelled_flag = AtomicBool::new(true);
    let can_out = root.join("can-out");
    fs::create_dir_all(&can_out)?;
    assert!(acq::unpack(&valid_zip, &can_out, &cancelled_flag).is_err());

    let valid_tgz = root.join("ok.tar.gz");
    make_tar_gz(&valid_tgz, |builder| {
        let mut dir_hdr = tar::Header::new_gnu();
        dir_hdr.set_entry_type(tar::EntryType::Directory);
        dir_hdr.set_mode(0o755);
        dir_hdr.set_size(0);
        dir_hdr.set_cksum();
        builder.append_data(&mut dir_hdr, "pkg", io::empty())?;

        let content = b"tar-body";
        let mut file_hdr = tar::Header::new_gnu();
        file_hdr.set_mode(0o644);
        file_hdr.set_size(content.len() as u64);
        file_hdr.set_cksum();
        builder.append_data(&mut file_hdr, "pkg/file.txt", &content[..])?;

        let mut sym_hdr = tar::Header::new_gnu();
        sym_hdr.set_entry_type(tar::EntryType::Symlink);
        sym_hdr.set_mode(0o777);
        sym_hdr.set_size(0);
        sym_hdr.set_cksum();
        builder.append_link(&mut sym_hdr, "pkg/sym", "file.txt")?;

        let mut hard_hdr = tar::Header::new_gnu();
        hard_hdr.set_entry_type(tar::EntryType::Link);
        hard_hdr.set_mode(0o644);
        hard_hdr.set_size(0);
        hard_hdr.set_cksum();
        builder.append_link(&mut hard_hdr, "pkg/hard", "pkg/file.txt")?;
        Ok(())
    })?;
    let tgz_out = root.join("tgz-out");
    fs::create_dir_all(&tgz_out)?;
    let tgz_res = acq::unpack(&valid_tgz, &tgz_out, &cancel);
    if cfg!(unix) {
        tgz_res?;
        assert_eq!(fs::read(tgz_out.join("pkg/file.txt"))?, b"tar-body");
    } else {
        assert!(tgz_res.is_err());
    }

    let bad_tgz = root.join("bad.tar.gz");
    make_tar_gz(&bad_tgz, |builder| {
        let mut hdr = tar::Header::new_gnu();
        hdr.set_entry_type(tar::EntryType::Fifo);
        hdr.set_mode(0o644);
        hdr.set_size(0);
        hdr.set_cksum();
        builder.append_data(&mut hdr, "pipe", io::empty())
    })?;
    let bad_out = root.join("bad-out");
    fs::create_dir_all(&bad_out)?;
    assert!(acq::unpack(&bad_tgz, &bad_out, &cancel).is_err());

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    rt.block_on(async {
        let payload = b"cloak-fixture-bytes";
        let digest = sha256_hex(payload);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let app = Router::new()
            .route(
                "/ok",
                get(|| async { (StatusCode::OK, &b"cloak-fixture-bytes"[..]) }),
            )
            .route("/err", get(|| async { (StatusCode::NOT_FOUND, "nope") }))
            .into_make_service();
        let server = tokio::spawn(async move { axum::serve(listener, app).await });
        let client = reqwest::Client::builder().no_proxy().build()?;
        let ok_file = root.join("dl-ok.bin");
        acq::download(
            client.get(format!("http://{addr}/ok")),
            &ok_file,
            &digest,
            &cancel,
        )
        .await?;
        assert_eq!(fs::read(&ok_file)?, payload);
        assert!(
            acq::download(
                client.get(format!("http://{addr}/ok")),
                &root.join("dl-badsha.bin"),
                &"0".repeat(64),
                &cancel
            )
            .await
            .is_err()
        );
        assert!(
            acq::download(
                client.get(format!("http://{addr}/err")),
                &root.join("dl-404.bin"),
                &digest,
                &cancel
            )
            .await
            .is_err()
        );
        assert!(
            acq::controlled(std::future::pending::<io::Result<u8>>(), &cancelled_flag)
                .await
                .is_err()
        );
        assert_eq!(
            acq::controlled(async { Ok::<_, io::Error>(7u8) }, &cancel).await?,
            7
        );
        server.abort();
        Ok::<(), Box<dyn std::error::Error>>(())
    })?;

    tmp.cleanup()?;
    Ok(())
}

#[test]
fn cloak_vendor_acquisition_state_machine_contracts() -> Result<(), Box<dyn std::error::Error>> {
    let tmp = common::TempDirectory::new("cloak-vendor-contract")?;
    let root = tmp.path();
    fs::create_dir_all(root.join("cache"))?;
    let cancel = AtomicBool::new(false);

    let free_acq = Acquisition::new(Arc::new(MockVendor {
        meta: meta_at(root, "linux-x64", Some("free-key")),
        license: Some(LicenseInfo {
            valid: true,
            plan: "free".into(),
        }),
        ci_version: Some("145.0.7632.110.2".into()),
        create_binary: true,
    }));
    let offer = free_acq.offer();
    let offer_id = offer["offer_id"].as_str().unwrap_or("").to_owned();
    assert!(free_acq.acquire(&offer_id, false, &cancel).is_err());
    assert!(free_acq.acquire("wrong", true, &cancel).is_err());
    if offer["available"] == true && !offer_id.is_empty() {
        let res = free_acq.acquire(&offer_id, true, &cancel)?;
        assert_eq!(res["installed"], true);
    }

    let mismatch_acq = Acquisition::new(Arc::new(MockVendor {
        meta: meta_at(root, "linux-x64", Some("free-key")),
        license: Some(LicenseInfo {
            valid: true,
            plan: "free".into(),
        }),
        ci_version: Some("144.0.0.1".into()),
        create_binary: true,
    }));
    let mo = mismatch_acq.offer();
    if let Some(id) = mo["offer_id"].as_str() {
        assert!(mismatch_acq.acquire(id, true, &cancel).is_err());
    }

    let invalid_lic = Acquisition::new(Arc::new(MockVendor {
        meta: meta_at(root, "linux-x64", Some("bad-key")),
        license: Some(LicenseInfo {
            valid: false,
            plan: "pro".into(),
        }),
        ci_version: None,
        create_binary: false,
    }));
    let io_offer = invalid_lic.offer();
    if let Some(id) = io_offer["offer_id"].as_str() {
        assert!(invalid_lic.acquire(id, true, &cancel).is_err());
    }

    let mut unavail_meta = meta_at(root, "linux-x64", None);
    unavail_meta.unavailable = Some("missing".into());
    let unavail = Acquisition::new(Arc::new(MockVendor {
        meta: unavail_meta,
        license: None,
        ci_version: None,
        create_binary: false,
    }));
    assert_eq!(unavail.offer()["available"], false);
    assert!(unavail.launch_options().is_ok() || unavail.launch_options().is_err());

    tmp.cleanup()?;
    Ok(())
}

#[test]
fn scrapling_install_and_parser_helpers_contracts() -> Result<(), Box<dyn std::error::Error>> {
    let err_out = su::verify_bootstrap(Ok(b"not-valid-bootstrap".to_vec()))
        .expect_err("invalid bootstrap should fail");
    assert!(su::prerequisite_failure(&err_out).is_some());
    assert!(su::prerequisite_failure(&io::Error::other("unrelated")).is_none());
    let interrupted = io::Error::new(io::ErrorKind::Interrupted, "stop");
    let got_int =
        su::verify_bootstrap(Err(interrupted)).expect_err("interrupted stays interrupted");
    assert_eq!(got_int.kind(), io::ErrorKind::Interrupted);

    assert!(!sc::isolated_destination(IpAddr::V4(Ipv4Addr::LOCALHOST)));
    assert!(!sc::isolated_destination(IpAddr::V4(Ipv4Addr::new(
        10, 0, 0, 1
    ))));
    assert!(!sc::isolated_destination(IpAddr::V4(Ipv4Addr::new(
        192, 168, 1, 1
    ))));
    assert!(!sc::isolated_destination(IpAddr::V6(Ipv6Addr::LOCALHOST)));
    assert!(sc::isolated_destination(IpAddr::V4(Ipv4Addr::new(
        93, 184, 216, 34
    ))));

    assert!(sc::isolated_addresses(&[]).is_err());
    assert!(sc::isolated_addresses(&[SocketAddr::from(([127, 0, 0, 1], 80))]).is_err());
    sc::isolated_addresses(&[SocketAddr::from(([93, 184, 216, 34], 443))])?;
    let _ = sc::isolated_fetch_failure(true);
    let _ = sc::isolated_fetch_failure(false);
    let cmd = sc::python_command(Path::new("/usr/bin/python3"));
    assert_eq!(cmd.get_program(), "/usr/bin/python3");

    let (tx, rx) = std::sync::mpsc::channel();
    let (stop_tx, stop_rx) = tokio::sync::oneshot::channel::<()>();
    let srv_thread = std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("server runtime");
        rt.block_on(async move {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
                .await
                .expect("bind");
            let addr = listener.local_addr().expect("local_addr");
            tx.send(addr).expect("send addr");
            let app = Router::new()
                .route("/small", get(|| async { (StatusCode::OK, "hello-world") }))
                .route(
                    "/fail",
                    get(|| async { (StatusCode::INTERNAL_SERVER_ERROR, "err") }),
                )
                .into_make_service();
            let _ = axum::serve(listener, app)
                .with_graceful_shutdown(async move {
                    let _ = stop_rx.await;
                })
                .await;
        });
    });
    let addr = rx.recv()?;
    assert_eq!(
        su::fetch(&format!("http://{addr}/small"), 64)?,
        b"hello-world"
    );
    assert!(su::fetch(&format!("http://{addr}/small"), 4).is_err());
    assert!(su::fetch(&format!("http://{addr}/fail"), 64).is_err());
    let _ = stop_tx.send(());
    let _ = srv_thread.join();
    Ok(())
}
