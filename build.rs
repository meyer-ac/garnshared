use std::{env, fs, io};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;
use cc::Build;

fn copy_dir(src: &Path, dst: &Path) -> io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let name = entry.file_name();
        if name == ".git" {
            continue;
        }
        let (from, to) = (entry.path(), dst.join(&name));
        if entry.file_type()?.is_dir() {
            copy_dir(&from, &to)?;
        } else {
            fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

fn run(cmd: &mut Command) {
    let status = cmd.status().expect("failed to spawn command");
    assert!(status.success(), "command failed: {:?}", cmd);
}

fn prepare_dirs(cc_build: &mut Build, src: &PathBuf, build: &PathBuf, install: &PathBuf, include: &PathBuf) {
    let ck_configure = src.join("configure");
    if !ck_configure.exists() {
        panic!("{} does not exists. Run `git submodule update --init`.", ck_configure.display());
    }

    let _ = fs::remove_dir_all(&build);
    copy_dir(&src, &build).expect("copy ck sources");

    run(Command::new("./configure")
        .current_dir(&build)
        .env_remove("PROFILE")
        .env("CC", cc_build.get_compiler().path())
        .arg(format!("--prefix={}", install.display())));
    run(Command::new("make")
        .current_dir(&build));
    run(Command::new("make")
        .current_dir(&build)
        .arg("install"));

    println!("cargo:rustc-link-search=native={}", install.join("lib").display());
    println!("cargo:rustc-link-lib=static=ck");
    println!("cargo:include={}", include.display());
}

fn generate_c_bindings(manifest: &PathBuf, cbindgen_config: &PathBuf, out_dir: &PathBuf, out_filename: &str) {
    let config = cbindgen::Config::from_file(cbindgen_config)
        .expect("open cbindgen config");

    cbindgen::Builder::new()
        .with_crate(manifest)
        .with_config(config)
        .generate()
        .expect("generace C bindings")
        .write_to_file(out_dir.join(out_filename));
}

fn copy_custom_ring_header(header: &PathBuf, dest: &PathBuf) {
    fs::copy(header, dest.join(header.file_name().unwrap())).expect("copy custom ring header");
}

fn build_ck(cc_build: &mut Build, out: &PathBuf, include: &PathBuf, custom_ring_header: &OsStr) {
    let bindings = bindgen::Builder::default()
        .header(include.join(custom_ring_header).to_str().unwrap())
        .clang_arg(format!("-I{}", include.display()))
        .allowlist_function("ck_.*")
        .allowlist_type("ck_.*")
        .allowlist_var("CK_.*")
        .blocklist_type("ObservableEvent")
        .raw_line("use crate::observable_event::ObservableEvent;")
        .wrap_static_fns(true)
        .wrap_static_fns_path(out.join("extern"))
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("generate ck bindings");

    bindings
        .write_to_file(out.join("bindings.rs"))
        .expect("write ck bindings");

    cc_build
        .file(out.join("extern.c"))
        .include(&include)
        .compile("ck_extern");
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    let mut cc_build = cc::Build::new();

    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());

    let cbindgen_config = manifest.join("src/cbindgen.toml");
    let c_bindings_filename = "garnshared_ck.h";

    let custom_ring_header = manifest.join("src/custom_ck_ring.h");

    let src = manifest.join("vendor/ck");
    let build = out.join("ck-build");
    let install = out.join("ck-install");
    let include = install.join("include");

    prepare_dirs(&mut cc_build, &src, &build, &install, &include);

    generate_c_bindings(&manifest, &cbindgen_config, &include, &c_bindings_filename);

    copy_custom_ring_header(&custom_ring_header, &include);

    build_ck(&mut cc_build, &out, &include, &custom_ring_header.file_name().unwrap());
}