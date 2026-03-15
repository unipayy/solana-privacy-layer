use criterion::{black_box, criterion_group, criterion_main, Criterion};
use solana_privacy::{crypto::*, routing::Router, PrivacyConfig};
use solana_sdk::pubkey::Pubkey;

fn bench_ephemeral_keypair_generation(c: &mut Criterion) {
    c.bench_function("generate_ephemeral_keypair", |b| {
        b.iter(|| {
            let _ = generate_ephemeral_keypair();
        });
    });
}

fn bench_address_derivation(c: &mut Criterion) {
    let seed = [0u8; 32];

    c.bench_function("derive_address", |b| {
        b.iter(|| {
            let _ = derive_address(black_box(&seed), black_box(0));
        });
    });
}

fn bench_router_initialization(c: &mut Criterion) {
    let config = PrivacyConfig::default();

    c.bench_function("router_new", |b| {
        b.iter(|| {
            let _ = Router::new(black_box(config.clone()));
        });
    });
}

criterion_group!(
    benches,
    bench_ephemeral_keypair_generation,
    bench_address_derivation,
    bench_router_initialization
);
criterion_main!(benches);
