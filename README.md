# Erasure Channel Explorer: Interactive Analysis of Noisy Binary Communication

> **An interactive web-based platform for exploring erasure thresholds, capacity curves, and coding strategies in noisy binary communication channels**

![Dual Threshold Heatmap](figures/dual_threshold_heatmap.png)

## Overview

Modern communication systems face unprecedented challenges in reliably transmitting information across channels that introduce uncertainty through both deliberate erasures (complete symbol loss) and inherent bit-flip errors. This project develops a comprehensive framework for optimizing erasure threshold policies in noisy binary channels, with particular focus on impulsive noise environments and adaptive coding strategies.

### Key Features

- **Interactive Visualization Platform**: Real-time parameter manipulation to explore capacity curves, probability distributions, and coding performance
- **Dual-Threshold Erasure Policies**: Advanced strategies for handling impulsive noise by erasing both very small and very large magnitude samples
- **High-Performance Computing**: Rust/WebAssembly backend for computational efficiency with a responsive Svelte frontend
- **Comprehensive Analysis Tools**: Gradient-based impact analysis to quantify marginal contributions of erasure thresholds

## Theoretical Foundation

This project bridges Shannon's information theory with practical coding schemes (Reed-Solomon and BCH codes), demonstrating how threshold-based erasure policies balance the fundamental trade-off between erasure and error probabilities.

![Single vs Dual Comparison](figures/single_vs_dual_comparison.png)

### Information-Theoretic Framework

The tool enables exploration of:
- **Channel capacity** as a function of erasure threshold τ
- **Error probability** (bit-flip rate) vs. **erasure probability** trade-offs
- **Conditional error rates** on non-erased symbols
- **Coding gain** for various BCH and Reed-Solomon configurations

## Impulsive Noise Modeling

For channels characterized by infrequent but large-amplitude disturbances, we introduce dual-threshold erasure policies that significantly outperform traditional single-threshold methods.

![Capacity vs Tau Upper](figures/capacity_vs_tau_U.png)
![Capacity vs Tau Lower](figures/capacity_vs_tau_L.png)

### Threshold Impact Analysis

Through gradient-based analysis, we quantify how outer threshold importance evolves:
- **Low-impulse scenarios**: 1-2% capacity impact
- **Heavy-impulse environments**: 40-50% capacity impact

This reveals critical design insights for adaptive erasure strategies in varying noise conditions.

![Gradient Impact Landscapes](figures/gradient_impact_landscapes.png)

## Applications

The Binary Erasure Channel abstraction provides a precise model for diverse physical phenomena:

### Communication Systems
- **Satellite & Cellular Networks**: Packet loss modeling and recovery
- **IoT Devices**: Energy-efficient error correction with limited resources
- **Underwater Acoustic**: Handling bursty impulsive noise

### Distributed Computing
- **Straggler Tolerance**: Mitigating slow workers in distributed systems
- **Edge Computing**: Fault tolerance with limited redundancy

### Emerging Technologies
- **Quantum Systems**: Decoherence modeling in quantum communication
- **Video Streaming**: Adaptive quality with packet loss
- **Distributed ML**: Gradient aggregation with stragglers

![BEC BSC Capacity Comparison](figures/bec_bsc_capacity_comparison.png)

## Technical Architecture

### Backend: Rust + WebAssembly
- High-performance numerical computations
- Efficient Gaussian mixture modeling
- Optimized BCH/Reed-Solomon capacity calculations
- Zero-cost abstractions for real-time updates

### Frontend: Svelte
- Reactive UI for parameter exploration
- Plotly.js integration for publication-quality graphics
- Responsive design for desktop and mobile

![Monte Carlo Convergence](figures/monte_carlo_convergence.png)

## Key Results

### Capacity Optimization
The platform demonstrates how erasure threshold selection dramatically affects channel capacity:

![Capacity Gain vs Q](figures/capacity_gain_vs_q.png)

- **Single-threshold policies**: Optimal for Gaussian noise
- **Dual-threshold policies**: Up to 40% capacity improvement in heavy impulsive noise (q > 0.3)
- **Threshold positioning**: Critical for maximizing mutual information

### Coding Strategy Analysis

![To Erase or Not to Erase](figures/ToEraseOrNotToErase.png)

The tool enables direct comparison of:
- Binary Erasure Channel (BEC) capacity
- Binary Symmetric Channel (BSC) capacity
- BCH code performance across varying parameters
- Reed-Solomon achievable rates

### BCH Code Performance

![BCH Performance Comparison](figures/BCH1.png)
![BCH Error Analysis](figures/BCH2.png)
![BCH Capacity Analysis](figures/BCH3.png)

## Interactive Features

### Real-Time Parameter Control
- **Noise variance** (σ₁, σ₂): Adjust Gaussian components
- **Signal amplitudes** (A₁, A₂): Control prior probabilities
- **Erasure thresholds** (τ_lower, τ_upper): Set decision boundaries
- **Impulse probability** (q): Model impulsive noise intensity

### Visualization Modes
- Probability density overlays with decision regions
- Capacity vs. threshold curves (interactive)
- Error/erasure probability breakdowns by signal class
- BCH code success probability surfaces
- Gradient impact heatmaps

![Threshold Visualization](figures/Threshold.png)

### Analysis Tools
- Automatic capacity maximization
- Comparative analysis (single vs. dual threshold)
- Export data for external analysis
- Publication-ready figure generation

## Research Contributions

1. **Unified Framework**: Connects erasure channel theory, coding theory, and interactive visualization
2. **Dual-Threshold Innovation**: Novel approach for impulsive noise with quantifiable performance gains
3. **Gradient Impact Metrics**: New methodology for threshold sensitivity analysis
4. **Open-Source Platform**: Extensible codebase for research and education

## Code Structure

```
github-readme/
├── README.md              # This file
├── rust-compute-lib.rs    # Core Rust/WASM computation engine
├── App.svelte             # Main Svelte application
├── App.css                # Styling and theming
└── figures/               # All visualization assets
    ├── dual_threshold_heatmap.png
    ├── single_vs_dual_comparison.png
    ├── capacity_vs_tau_U.png
    ├── capacity_vs_tau_L.png
    └── ... (additional figures)
```

## Getting Started

### Prerequisites
- Rust (latest stable)
- Node.js & npm
- wasm-pack

### Installation

```bash
# Clone the repository
git clone https://github.com/yourusername/erasure-channel-explorer.git
cd erasure-channel-explorer

# Build Rust/WASM backend
cd rust-compute
wasm-pack build --target web

# Install frontend dependencies
cd ..
npm install

# Run development server
npm run dev
```

## Usage Examples

### Exploring Gaussian Channels
1. Set σ₁ = σ₂ = 1.0 for symmetric noise
2. Vary τ from 0 to 2.0
3. Observe capacity curve peaking at optimal threshold

### Modeling Impulsive Noise
1. Set q = 0.2 for 20% impulse probability
2. Configure dual thresholds (e.g., τ_lower = 0.5, τ_upper = 3.0)
3. Compare with single-threshold performance

### BCH Code Analysis
1. Select BCH(15, 7) configuration
2. Sweep erasure threshold
3. Identify maximum success probability region

## Future Directions

- **Adaptive thresholding**: Machine learning-based threshold selection
- **Multi-level modulation**: Extension to M-ary signaling
- **Fading channels**: Time-varying impulsive noise models
- **Rateless codes**: Integration with fountain codes (LT, Raptor)
- **Quantum erasure channels**: Modeling decoherence in qubit systems

## Citation

If you use this work in your research, please cite:

```bibtex
@mastersthesis{contreras2025erasure,
  title={Tool For Exploring Erasure Thresholds in Noisy Binary Communication Channels: Analyzing Trade-Offs Between Erasure and Bit-Flip Errors for Improved Reliability and Capacity},
  author={Contreras, Julio},
  year={2025},
  school={[Your University]}
}
```

## License

This project is open-source under the MIT License. See `LICENSE` file for details.

## Acknowledgments

This work builds upon foundational concepts in information theory by Claude Shannon and practical coding theory by Irving Reed, Gustave Solomon, Raj Bose, and Dwijendra Ray-Chaudhuri.

---

**Author**: Julio Contreras
**Year**: 2025
**Tech Stack**: Rust, WebAssembly, Svelte, Plotly.js
**Thesis**: Master's Thesis in [Your Program]

For questions or collaboration opportunities, please open an issue or contact [your-email@domain.com].
