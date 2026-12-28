# ab-sim

A lightweight, high-speed **Bayesian A/B Testing & Monte Carlo Simulator** written in Rust. Designed for minimal disk and memory footprints using only essential crates (`rand` and `rand_distr`), capable of running 1,000,000+ Monte Carlo simulations in a fraction of a second.

## Features

- **Bayesian A/B Testing (Beta-Binomial Model):** Computes the posterior probability that Variant B outperforms Variant A (`P(B > A)`).
- **Relative Lift Estimation:** Calculates the expected relative lift along with the **95% Credible Interval**.
- **Minimal Dependencies:** Built with only `rand` and `rand_distr` to keep compile times fast and build artifacts small.
- **Built-in Timing:** Measures and displays simulation execution time out of the box.

## Statistical Methodology

Each variant's conversion rate is modeled using a **Beta distribution** with an uninformative uniform prior $\text{Beta}(1, 1)$:

$$\text{Rate}_A \sim \text{Beta}(\text{conversions}_A + 1,\; \text{visitors}_A - \text{conversions}_A + 1)$$

$$\text{Rate}_B \sim \text{Beta}(\text{conversions}_B + 1,\; \text{visitors}_B - \text{conversions}_B + 1)$$

For each Monte Carlo iteration, a conversion rate is sampled from both posterior distributions to compute:
- **Win Probability:** The proportion of iterations where $\text{Rate}_B > \text{Rate}_A$.
- **Relative Lift:** $\frac{\text{Rate}_B - \text{Rate}_A}{\text{Rate}_A}$, from which the mean and the 2.5th–97.5th percentiles (95% Credible Interval) are derived.

## Project Structure

```text
ab-sim/
├── Cargo.toml
└── src/
    ├── main.rs        # Entry point, input configuration, and output formatting
    └── simulator.rs   # Data structures and Monte Carlo simulation logic