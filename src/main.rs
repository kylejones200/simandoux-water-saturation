use simandoux_water_saturation::{archie, simandoux_modified};

fn main() {
    let phi = 0.18;
    let rt = 12.0;
    let rw = 0.05;
    let a = 1.0;
    let m = 2.0;
    let n = 2.0;
    let rsh = 4.0;

    let clean = simandoux_modified(phi, rt, 0.0, rsh, rw, a, m).expect("clean simandoux");
    let arch = archie(phi, rt, rw, a, m, n).expect("archie");
    println!("Clean-sand limit check (Vsh = 0):");
    println!("  Simandoux Sw = {clean:.6}");
    println!("  Archie Sw    = {arch:.6}");
    println!(
        "  |Δ|          = {:.3e} {}",
        (clean - arch).abs(),
        if (clean - arch).abs() < 1e-12 {
            "(pass)"
        } else {
            "(fail)"
        }
    );

    let shaly = simandoux_modified(0.20, 5.0, 0.40, 1.0, 0.05, 1.0, 2.0).expect("shaly");
    println!("\nShaly example (phi=0.20, Rt=5, Vsh=0.40, Rsh=1):");
    println!("  Simandoux Sw = {shaly:.6}");
}
