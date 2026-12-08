//! Embeds the Windows manifest (Common Controls v6, which the native dialog code imports from) and
//! version info in studioultra-cli.exe. Nothing to do on other systems.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    windows::embed();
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

    pub fn embed() {
        let mut res = winresource::WindowsResource::new();
        res.set("ProductName", "Studio Ultra")
            .set("FileDescription", "Studio Ultra command line")
            .set("CompanyName", "Ryvont")
            .set("LegalCopyright", "Copyright (c) 2026 Ryvont")
            .set("OriginalFilename", "studioultra-cli.exe")
            .set_manifest(MANIFEST);
        if let Err(e) = res.compile() {
            println!("cargo:warning=studioultra-cli.exe built without its manifest: {e}");
        }
    }
}

#[cfg(not(windows))]
mod windows {
    pub fn embed() {}
}
