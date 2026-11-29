//! ML-DSA-65 handshake benchmark: keygen / sign / verify breakdown, using the
//! same `polygone_core::sign` API the handshake path uses.
//! Target: sign+verify <= 200 µs per handshake (D2 decision gate).
//!
//! Honest reporting: the D2 gate was set at <= 200 µs total. This bench
//! prints the per-step numbers and the compilation profile so the gate can
//! be evaluated with data. The 200 µs threshold is an opt-in performance
//! gate (`POLYGONE_D2_GATE=1`), not a correctness assertion: a debug build
//! on a power-capped CPU must not turn `cargo test --all-targets` red.

use polygone_core::sign;
use std::hint::black_box;

const ITER: usize = 1000;

/// Time `f` over `ITER` iterations, returning the average in microseconds.
fn avg_us(mut f: impl FnMut()) -> f64 {
    let mut total_ns = 0u128;
    for _ in 0..ITER {
        let start = std::time::Instant::now();
        f();
        total_ns += start.elapsed().as_nanos();
    }
    total_ns as f64 / ITER as f64 / 1_000.0
}

fn main() {
    // Warmup (avx2 init, page faults)
    for _ in 0..10 {
        let kp = sign::generate_keypair().unwrap();
        let sig = kp.signer.sign(b"polygone handshake benchmark");
        black_box(kp.verifier.verify(b"polygone handshake benchmark", &sig));
    }

    let msg = b"polygone handshake benchmark";

    let keygen_us = avg_us(|| {
        black_box(sign::generate_keypair().unwrap());
    });

    let kp = sign::generate_keypair().unwrap();
    let sign_us = avg_us(|| {
        black_box(kp.signer.sign(msg));
    });

    let sig = kp.signer.sign(msg);
    let verify_us = avg_us(|| {
        black_box(kp.verifier.verify(msg, &sig));
    });

    let total_us = sign_us + verify_us;
    let hps = 1_000_000.0 / total_us;

    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    println!("ITER={ITER}  profile={profile}");
    println!("  keygen  : {keygen_us:8.3} µs");
    println!("  sign    : {sign_us:8.3} µs");
    println!("  verify  : {verify_us:8.3} µs");
    println!("  total   : {total_us:8.3} µs  (sign+verify, per handshake)");
    println!("  capacity: {hps:8.0} handshakes/sec/core");

    let gate_enabled = matches!(std::env::var("POLYGONE_D2_GATE").as_deref(), Ok("1"));
    if total_us > 200.0 {
        eprintln!("D2 GATE: {total_us:.3} µs > 200 µs ({profile})");
        if gate_enabled {
            std::process::exit(1);
        }
        println!("=> D2 objectif non atteint sur cette machine : mesure seule.");
        println!(
            "   POLYGONE_D2_GATE=1 rend le seuil bloquant (build release, machine de référence)."
        );
    } else {
        println!("D2 GATE PASSED: {total_us:.3} µs <= 200 µs ({profile})");
    }
}
