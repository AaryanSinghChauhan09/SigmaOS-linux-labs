use linux_labs::*;
use std::path::Path;
use std::process::Command;

fn main() {
    let kver = Command::new("uname")
        .arg("-r")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    println!("kernel: {kver}");
    let vers = tools_versions(Path::new("/usr/lib/linux-tools"));
    println!(
        "linux-tools versions: {} ({})",
        vers.len(),
        vers.last().map(String::as_str).unwrap_or("-")
    );
    if let Some(latest) = vers.last() {
        let tools = scan_tools_dir(Path::new(&format!("/usr/lib/linux-tools/{latest}")));
        println!("tools in {latest}: {}", tools.len());
        for t in tools.iter().take(12) {
            println!("  {} [{}]", t.name, t.kind);
        }
    }
    println!("kselftest: {:?}", kselftest_path(Path::new("/"), &kver));
    for b in ["perf", "bpftool", "bpftrace", "crash", "drgn"] {
        let ok = Command::new("which")
            .arg(b)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        println!("  {b}: {}", if ok { "present" } else { "missing" });
    }
}
