use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=resources/leha-snap.rc");
    println!("cargo:rerun-if-changed=resources/leha-snap.manifest");
    println!("cargo:rerun-if-changed=assets/branding/leha-snap.ico");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let rc_path = PathBuf::from("resources/leha-snap.rc");
    if !rc_path.exists() {
        println!("cargo:warning=Resource script resources/leha-snap.rc not found");
        return;
    }

    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_env == "msvc" {
        let res_path = out_dir.join("leha-snap.res");
        let status = find_rc_exe().and_then(|rc| {
            Command::new(rc)
                .arg("/nologo")
                .arg("/I")
                .arg(".")
                .arg("/fo")
                .arg(&res_path)
                .arg(&rc_path)
                .status()
                .ok()
        });

        match status {
            Some(s) if s.success() && res_path.exists() => {
                println!("cargo:rustc-link-arg-bins={}", res_path.display());
            }
            _ => {
                println!("cargo:warning=rc.exe not found or failed; building without embedded Windows resource");
            }
        }
    } else if target_env == "gnu" {
        let obj_path = out_dir.join("leha-snap.o");
        let windres_candidates = ["windres", "x86_64-w64-mingw32-windres"];
        let mut built = false;
        for tool in windres_candidates {
            if let Ok(s) = Command::new(tool)
                .arg("-I")
                .arg(".")
                .arg(&rc_path)
                .arg("-O")
                .arg("coff")
                .arg("-o")
                .arg(&obj_path)
                .status()
            {
                if s.success() && obj_path.exists() {
                    println!("cargo:rustc-link-arg-bins={}", obj_path.display());
                    built = true;
                    break;
                }
            }
        }
        if !built {
            println!("cargo:warning=windres not found or failed; building without embedded Windows resource");
        }
    }
}

fn find_rc_exe() -> Option<PathBuf> {
    if let Ok(output) = Command::new("rc.exe").arg("/?").output() {
        if output.status.success() || !output.stdout.is_empty() || !output.stderr.is_empty() {
            return Some(PathBuf::from("rc.exe"));
        }
    }

    let kits_root = PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entries) = std::fs::read_dir(&kits_root) {
        let mut versions: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|v| v.path()))
            .filter(|p| p.is_dir())
            .collect();
        versions.sort();
        versions.reverse();
        for ver in versions {
            let candidate = ver.join("x64").join("rc.exe");
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }
    None
}
