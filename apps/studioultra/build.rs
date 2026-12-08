//! Windows only: embed the app icon and version info (VERSIONINFO) into `studioultra.exe`, so it
//! shows in Explorer, the taskbar, the Start menu and Alt-Tab. Also selects the build channel.
//!
//! On every other target the resource step does nothing (`winresource` is only a build-dependency
//! on Windows hosts). A missing resource compiler is a warning, unless `STUDIOULTRA_REQUIRE_WINRES=1`
//! (for release and nightly builds) turns it into an error.

// `windows_icon_path` is only called by the `#[cfg(windows)]` resource step below, so a Linux or
// macOS `cargo clippy -- -D warnings` would fail on it without this.
#[cfg_attr(not(windows), allow(dead_code))]
#[path = "src/build_channel.rs"]
mod build_channel;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../assets/app-icon/studioultra.ico");
    println!("cargo:rerun-if-changed=../../assets/app-icon/studioultra-nightly.ico");
    println!("cargo:rerun-if-env-changed=STUDIOULTRA_REQUIRE_WINRES");
    println!("cargo:rerun-if-env-changed=STUDIOULTRA_BUILD_CHANNEL");
    println!("cargo:rerun-if-env-changed=STUDIOULTRA_VERSION");
    println!("cargo:rustc-check-cfg=cfg(studioultra_nightly_v1)");
    let nightly = match std::env::var("STUDIOULTRA_BUILD_CHANNEL").as_deref() {
        Ok("nightly-v1") => {
            println!("cargo:rustc-cfg=studioultra_nightly_v1");
            true
        }
        // An empty value (an unset CI input) means the default stable build.
        Ok("stable" | "") | Err(std::env::VarError::NotPresent) => false,
        _ => {
            eprintln!("unsupported STUDIOULTRA_BUILD_CHANNEL (expected stable or nightly-v1)");
            std::process::exit(1);
        }
    };
    println!("cargo:rerun-if-env-changed=STUDIOULTRA_BUILD_SHA");
    println!("cargo:rerun-if-env-changed=STUDIOULTRA_BUILD_DATE");
    // The version the binary reports: the exact nightly feed identity, or the workspace version.
    let built_version = if nightly {
        let version = match std::env::var("STUDIOULTRA_VERSION") {
            Ok(version) if build_channel::is_nightly_version(&version) => version,
            _ => {
                eprintln!("nightly-v1 requires an explicit STUDIOULTRA_VERSION feed identity");
                std::process::exit(1);
            }
        };
        // The feed identity names the commit and the original run's date: refuse a build whose
        // prepared values do not agree, so a rebuilt or relabelled tree cannot ship as Nightly.
        let sha = std::env::var("STUDIOULTRA_BUILD_SHA").unwrap_or_default();
        let date = std::env::var("STUDIOULTRA_BUILD_DATE").unwrap_or_default();
        let hex = |s: &str| s.len() == 40 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        let digits = |s: &str| s.len() == 10 && s.bytes().all(|b| b.is_ascii_digit() || b == b'-');
        let version_date = version.split("-nightly.").nth(1).and_then(|rest| rest.split('.').next()).unwrap_or_default();
        if !hex(&sha) || sha.get(..12) != version.rsplit(".g").next() || !digits(&date) || date.replace('-', "") != version_date {
            eprintln!("nightly-v1 requires STUDIOULTRA_BUILD_SHA and STUDIOULTRA_BUILD_DATE matching STUDIOULTRA_VERSION");
            std::process::exit(1);
        }
        println!("cargo:rustc-env=STUDIOULTRA_BUILT_COMMIT={sha}");
        version
    } else {
        std::env::var("CARGO_PKG_VERSION").unwrap_or_default()
    };
    println!("cargo:rustc-env=STUDIOULTRA_BUILT_VERSION={built_version}");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    windows::embed_resources(nightly, &built_version);
}

#[cfg(windows)]
mod windows {
    const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
    </application>
  </compatibility>
</assembly>
"#;

    pub fn embed_resources(nightly: bool, version: &str) {
        let mut res = winresource::WindowsResource::new();
        res.set_icon(super::build_channel::windows_icon_path(nightly))
            .set("ProductName", if nightly { "Studio Ultra Nightly" } else { "Studio Ultra" })
            .set("FileDescription", if nightly { "Studio Ultra Nightly video editor" } else { "Studio Ultra video editor" })
            .set("CompanyName", "Ryvont")
            .set("LegalCopyright", "Copyright (c) 2026 Ryvont")
            .set("OriginalFilename", "studioultra.exe")
            .set("InternalName", "studioultra")
            // Common Controls v6: the native dialogs import TaskDialog and the window-subclass
            // functions, which only v6 exports; without this the loader refuses to start the exe.
            .set_manifest(MANIFEST);
        if nightly {
            // The Launcher verifies the PE ProductVersion against the exact feed identity, not FileVersion.
            res.set("ProductVersion", version);
        }
        if let Err(e) = res.compile() {
            if std::env::var_os("STUDIOULTRA_REQUIRE_WINRES").is_some() {
                panic!("embedding Windows resources failed: {e}");
            }
            println!("cargo:warning=studioultra.exe built without icon/version resources: {e}");
        }
    }
}

/// Cross-compiling for Windows from macOS or Linux: `winresource` is not available on this host.
#[cfg(not(windows))]
mod windows {
    pub fn embed_resources(_nightly: bool, _version: &str) {
        // The release and nightly builds require the icon and the PE `ProductVersion` the Launcher
        // verifies, so a cross-build that cannot embed them fails instead of shipping without.
        if std::env::var_os("STUDIOULTRA_REQUIRE_WINRES").is_some() {
            panic!("STUDIOULTRA_REQUIRE_WINRES=1 needs a Windows host: a cross-compiled studioultra.exe has no icon or ProductVersion");
        }
        println!("cargo:warning=studioultra.exe built without icon/version resources (cross-compiled from a non-Windows host)");
    }
}
