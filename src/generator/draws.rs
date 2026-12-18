//! Each independent source advances exactly once per month.
use crate::scenario::{Company, Noise, Scenario};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use rand_distr::StandardNormal;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub(super) fn stream(seed: u64, domain: u8, key: &str) -> ChaCha8Rng {
    let digest = Sha256::new()
        .chain_update(seed.to_le_bytes())
        .chain_update([domain])
        .chain_update(key.as_bytes())
        .finalize();
    ChaCha8Rng::from_seed(digest.into())
}

pub(super) struct Streams {
    market: ChaCha8Rng,
    sectors: BTreeMap<String, (ChaCha8Rng, f64)>,
    companies: BTreeMap<String, ChaCha8Rng>,
}

impl Streams {
    pub fn new(scenario: &Scenario, seed: u64) -> Self {
        let mut sectors = BTreeMap::new();
        let mut companies = BTreeMap::new();
        for company in &scenario.companies {
            sectors
                .entry(company.sector.clone())
                .or_insert_with(|| (stream(seed, 1, &company.sector), 0.0));
            companies.insert(company.id.clone(), stream(seed, 2, &company.id));
        }
        Self {
            market: stream(seed, 0, ""),
            sectors,
            companies,
        }
    }

    pub fn advance(&mut self, noise: &Noise) -> f64 {
        for (rng, shock) in self.sectors.values_mut() {
            *shock = rng.sample::<f64, _>(StandardNormal) * noise.sector;
        }
        self.market.sample::<f64, _>(StandardNormal) * noise.market
    }

    pub fn shocks(&mut self, company: &Company, noise: &Noise) -> (f64, f64) {
        let rng = self
            .companies
            .get_mut(&company.id)
            .expect("stream per company");
        (
            self.sectors[&company.sector].1,
            rng.sample::<f64, _>(StandardNormal) * noise.company,
        )
    }
}
