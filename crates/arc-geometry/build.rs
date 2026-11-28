use std::{env, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=native/bridge.cpp");
    println!("cargo:rerun-if-env-changed=OCCT_ROOT");
    let root = env::var_os("OCCT_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../.tools/occt-7.9.3/opencascade-7.9.3-vc14-64")
        });
    assert!(
        root.join("inc/Standard_Version.hxx").is_file(),
        "OCCT 7.9.3 is missing. Run scripts/setup.ps1 or set OCCT_ROOT to its SDK root."
    );
    cc::Build::new()
        .cpp(true)
        .std("c++17")
        .flag_if_supported("/EHsc")
        .flag_if_supported("/MD")
        .include(root.join("inc"))
        .file("native/bridge.cpp")
        .compile("arc_occt_bridge");
    println!(
        "cargo:rustc-link-search=native={}",
        root.join("win64/vc14/lib").display()
    );
    for lib in [
        "TKHLR",
        "TKMesh",
        "TKPrim",
        "TKTopAlgo",
        "TKGeomAlgo",
        "TKBRep",
        "TKGeomBase",
        "TKG3d",
        "TKG2d",
        "TKMath",
        "TKernel",
    ] {
        println!("cargo:rustc-link-lib=dylib={lib}");
    }
}
