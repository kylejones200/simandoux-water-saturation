use simandoux_water_saturation::{archie, simandoux_modified};

fn close(a: f64, b: f64) {
    assert!(
        (a - b).abs() < 1e-12,
        "expected {a} ≈ {b}, |Δ|={}",
        (a - b).abs()
    );
}

#[test]
fn simandoux_golden_value() {
    close(
        simandoux_modified(0.20, 5.0, 0.40, 1.0, 0.05, 1.0, 2.0).unwrap(),
        0.309_016_994_374_947_4,
    );
}

#[test]
fn simandoux_collapses_to_archie_when_shale_vanishes() {
    let clean = simandoux_modified(0.18, 12.0, 0.0, 4.0, 0.05, 1.0, 2.0).unwrap();
    let arch = archie(0.18, 12.0, 0.05, 1.0, 2.0, 2.0).unwrap();
    close(clean, arch);
}

#[test]
fn simandoux_stays_solvable_where_high_shale_volume() {
    for vsh in [0.25, 0.5, 0.75, 0.9] {
        let sw = simandoux_modified(0.20, 5.0, vsh, 1.0, 0.05, 1.0, 2.0);
        assert!(sw.is_some(), "no solution at Vsh={vsh}");
        assert!(sw.unwrap().is_finite());
    }
}

#[test]
fn simandoux_saturation_falls_as_shale_volume_rises() {
    let mut previous = f64::INFINITY;
    for i in 0..=20 {
        let vsh = f64::from(i) / 20.0;
        let sw = simandoux_modified(0.20, 5.0, vsh, 1.0, 0.05, 1.0, 2.0).unwrap();
        assert!(sw <= previous + 1e-12);
        previous = sw;
    }
}
