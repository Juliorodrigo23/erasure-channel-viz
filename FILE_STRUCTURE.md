# GitHub README Directory Structure

This directory contains all materials needed for the GitHub repository README.

## Contents

### Documentation
- `README.md` - Main GitHub README with project overview, theory, and usage instructions
- `FILE_STRUCTURE.md` - This file

### Source Code
- `rust-compute-lib.rs` - Core Rust/WebAssembly computation engine (36KB)
  - Gaussian PDF calculations
  - Bernoulli-Gaussian mixture models
  - Channel capacity computations
  - BCH code performance analysis
  - Overlap and erasure calculations

- `App.svelte` - Main Svelte application frontend (324KB)
  - Interactive parameter controls
  - Real-time visualization updates
  - Plotly.js integration
  - State management

- `App.css` - Application styling and theming (67KB)
  - Dark mode styling
  - Responsive layout
  - Component styling

### Figures (`figures/` directory)

All visualizations referenced in the README:

#### Channel Analysis
- `dual_threshold_heatmap.png` (277KB) - Heatmap showing capacity across dual-threshold configurations
- `single_vs_dual_comparison.png` (246KB) - Performance comparison of single vs dual thresholds
- `capacity_vs_tau_U.png` (167KB) - Capacity as function of upper threshold
- `capacity_vs_tau_L.png` (178KB) - Capacity as function of lower threshold
- `gradient_impact_landscapes.png` (321KB) - Threshold impact sensitivity analysis

#### Capacity and Performance
- `bec_bsc_capacity_comparison.png` (327KB) - BEC vs BSC capacity comparison
- `capacity_gain_vs_q.png` (340KB) - Capacity gain as function of impulse probability
- `monte_carlo_convergence.png` (275KB) - Monte Carlo simulation convergence analysis

#### BCH Code Analysis
- `BCH1.png` (89KB) - BCH code performance visualization 1
- `BCH2.png` (77KB) - BCH code error analysis 2
- `BCH3.png` (94KB) - BCH code capacity analysis 3

#### Decision Theory
- `Threshold.png` (101KB) - Threshold visualization and decision regions
- `ToEraseOrNotToErase.png` (360KB) - Erasure decision strategy comparison

#### Impulsive Noise
- `ImpNoise1.png` (496KB) - Impulsive noise model visualization 1
- `ImpNoise2.png` (505KB) - Impulsive noise model visualization 2
- `Screenshot 2025-11-04 at 6.38.51 PM.png` (478KB) - Additional visualization

## Total Size
- **Total directory size**: ~4.5 MB
- **Figures total**: ~4.0 MB (16 images)
- **Source code total**: ~427 KB (3 files)

## Usage

This entire directory can be:
1. Uploaded directly to a GitHub repository
2. Used as the root of a GitHub Pages site
3. Distributed as a standalone documentation package

## Figure Attribution

All figures are generated from the interactive tool or exported from the thesis document. They illustrate:
- Theoretical channel capacity limits
- Practical coding scheme performance
- Threshold optimization strategies
- Impulsive noise modeling results

## License

All materials are part of the thesis project and available under MIT License (see main README).
