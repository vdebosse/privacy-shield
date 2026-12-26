use std::{env, fs, path::PathBuf};

fn parse_version(version: &str) -> [u16; 3] {
    let parts: Vec<_> = version.split('.').collect();
    assert!(
        parts.len() == 3,
        "version must have three numeric components: {version}"
    );
    let mut result = [0; 3];
    for (index, part) in parts.iter().enumerate() {
        assert!(
            !part.is_empty()
                && part.bytes().all(|byte| byte.is_ascii_digit())
                && (part.len() == 1 || !part.starts_with('0')),
            "invalid version component in {version}"
        );
        result[index] = part
            .parse()
            .unwrap_or_else(|_| panic!("version component exceeds 65535: {version}"));
    }
    result
}

fn main() {
    println!("cargo:rerun-if-changed=icon.ico");
    println!("cargo:rerun-if-changed=privacy-shield.rc");
    println!("cargo:rerun-if-changed=privacy-shield.manifest");
    println!("cargo:rerun-if-changed=VERSION");
    println!("cargo:rerun-if-env-changed=PRIVACY_SHIELD_BUILD_VERSION");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let baseline = fs::read_to_string("VERSION").expect("failed to read VERSION");
        let baseline = baseline.trim();
        let baseline_parts = parse_version(baseline);
        assert_eq!(baseline_parts[2], 0, "VERSION must end in .0");
        let version = match env::var("PRIVACY_SHIELD_BUILD_VERSION") {
            Ok(value) => value,
            Err(env::VarError::NotPresent) => baseline.to_owned(),
            Err(error) => panic!("invalid PRIVACY_SHIELD_BUILD_VERSION: {error}"),
        };
        let parts = parse_version(&version);
        assert_eq!(
            parts[..2],
            baseline_parts[..2],
            "build version major and minor must match VERSION"
        );
        let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is not set"));
        let header = format!(
            "#define PS_VERSION_NUMERIC {},{},{},0\n#define PS_VERSION_STRING \"{}\"\n",
            parts[0], parts[1], parts[2], version
        );
        fs::write(out_dir.join("version-info.h"), header)
            .expect("failed to write Windows version metadata");
        println!("cargo:rustc-env=PRIVACY_SHIELD_VERSION={version}");
        embed_resource::compile(
            "privacy-shield.rc",
            embed_resource::ParamsIncludeDirs([&out_dir]),
        )
        .manifest_required()
        .expect("failed to embed Windows application resources");
    }
}
