mod simulator;

use simulator::{run_bayesian_ab, Variant};
use std::time::Instant;

fn main() {
    let control = Variant {
        visitors: 10_000,
        conversions: 420,
    };
    let treatment = Variant {
        visitors: 10_000,
        conversions: 465,
    };
    let iterations = 1_000_000;

    let start = Instant::now();
    match run_bayesian_ab(&control, &treatment, iterations) {
        Ok(res) => {
            let elapsed = start.elapsed();
            println!("Iterations: {}", iterations);
            println!("P(B > A): {:.2}%", res.prob_b_beats_a * 100.0);
            println!("Expected Relative Lift: {:+.2}%", res.mean_lift * 100.0);
            println!(
                "95% Credible Interval: [{:+.2}%, {:+.2}%]",
                res.ci_lower * 100.0,
                res.ci_upper * 100.0
            );
            println!("Elapsed: {:?}", elapsed);
        }
        Err(e) => eprintln!("Error: {}", e),
    }
}
