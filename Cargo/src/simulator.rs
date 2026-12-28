use rand::thread_rng;
use rand_distr::{Beta, Distribution};

pub struct Variant {
    pub visitors: u64,
    pub conversions: u64,
}

pub struct SimulationResult {
    pub prob_b_beats_a: f64,
    pub mean_lift: f64,
    pub ci_lower: f64,
    pub ci_upper: f64,
}

pub fn run_bayesian_ab(
    control: &Variant,
    treatment: &Variant,
    iterations: usize,
) -> Result<SimulationResult, String> {
    if control.conversions > control.visitors || treatment.conversions > treatment.visitors {
        return Err("Conversions cannot exceed visitors".to_string());
    }
    if iterations == 0 {
        return Err("Iterations must be greater than zero".to_string());
    }

    let alpha_a = control.conversions as f64 + 1.0;
    let beta_a = (control.visitors - control.conversions) as f64 + 1.0;
    let alpha_b = treatment.conversions as f64 + 1.0;
    let beta_b = (treatment.visitors - treatment.conversions) as f64 + 1.0;

    let dist_a = Beta::new(alpha_a, beta_a).map_err(|e| e.to_string())?;
    let dist_b = Beta::new(alpha_b, beta_b).map_err(|e| e.to_string())?;

    let mut rng = thread_rng();
    let mut b_wins = 0usize;
    let mut lifts = Vec::with_capacity(iterations);
    let mut lift_sum = 0.0;

    for _ in 0..iterations {
        let rate_a = dist_a.sample(&mut rng);
        let rate_b = dist_b.sample(&mut rng);

        if rate_b > rate_a {
            b_wins += 1;
        }

        let lift = (rate_b - rate_a) / rate_a.max(f64::EPSILON);
        lift_sum += lift;
        lifts.push(lift);
    }

    lifts.sort_by(|a, b| a.total_cmp(b));

    let lower_idx = ((iterations as f64) * 0.025) as usize;
    let upper_idx = (((iterations as f64) * 0.975) as usize).min(iterations - 1);

    Ok(SimulationResult {
        prob_b_beats_a: (b_wins as f64) / (iterations as f64),
        mean_lift: lift_sum / (iterations as f64),
        ci_lower: lifts[lower_idx],
        ci_upper: lifts[upper_idx],
    })
}