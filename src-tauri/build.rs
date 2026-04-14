use std::{env, path::Path};

const BUILD_ENV_KEYS: &[&str] = &[
    "VANTAGE_AUTH_SERVICE_URL",
    "VANTAGE_AUTH_SERVICE_COMPLETE_URL",
];

fn main() {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("missing CARGO_MANIFEST_DIR");
    let manifest_path = Path::new(&manifest_dir);

    export_env_file(&manifest_path.join(".env"));
    export_env_file(&manifest_path.join("../.env"));

    tauri_build::build()
}

fn export_env_file(path: &Path) {
    println!("cargo:rerun-if-changed={}", path.display());

    if !path.exists() {
        return;
    }

    let Ok(iter) = dotenvy::from_path_iter(path) else {
        return;
    };

    for item in iter.flatten() {
        if BUILD_ENV_KEYS.contains(&item.0.as_str()) && env::var_os(&item.0).is_none() {
            println!("cargo:rustc-env={}={}", item.0, item.1);
        }
    }
}
