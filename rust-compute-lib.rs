use wasm_bindgen::prelude::*;
use std::f64::consts::PI;

// Import the `console.log` function from the browser
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

// Define a macro for easier console logging
macro_rules! console_log {
    ($($t:tt)*) => (log(&format_args!($($t)*).to_string()))
}

// When the `console_error_panic_hook` feature is enabled, we can call the
// `set_panic_hook` function at least once during initialization, and then
// we will get better error messages if our code ever panics.
pub fn set_panic_hook() {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}

// Basic Gaussian function
#[wasm_bindgen]
pub fn gaussian(x: f64, center: f64, sigma: f64, amplitude: f64) -> f64 {
    let sqrt_2pi = (2.0 * PI).sqrt();
    let coefficient = amplitude / (sqrt_2pi * sigma);
    let exponent = -((x - center).powi(2)) / (2.0 * sigma.powi(2));
    coefficient * exponent.exp()
}

// Gaussian PDF helper (normalized) - needed for BG model
pub fn gaussian_pdf(x: f64, mu: f64, sigma: f64) -> f64 {
    let sigma_clamped = sigma.max(1e-10); // Prevent division by zero
    let sqrt_2pi = (2.0 * PI).sqrt();
    let coeff = 1.0 / (sqrt_2pi * sigma_clamped);
    let exponent = -((x - mu).powi(2)) / (2.0 * sigma_clamped.powi(2));
    coeff * exponent.exp()
}

// Bernoulli–Gaussian (BG) class-conditional PDF:
// With probability (1-q) use small variance sigma0, with probability q use large variance sigma1.
// 'amplitude' plays the same role as in your current code (acts like a prior/weight).
#[wasm_bindgen]
pub fn bg_pdf(
    x: f64,
    center: f64,
    sigma0: f64,
    sigma1: f64,
    q: f64,
    amplitude: f64
) -> f64 {
    let q_clamped = q.max(0.0).min(1.0);
    let base = (1.0 - q_clamped) * gaussian_pdf(x, center, sigma0)
            + q_clamped * gaussian_pdf(x, center, sigma1);
    amplitude * base
}

// Fast binary entropy function
#[wasm_bindgen]
pub fn binary_entropy(p: f64) -> f64 {
    if p == 0.0 || p == 1.0 {
        return 0.0;
    }
    -p * p.log2() - (1.0 - p) * (1.0 - p).log2()
}

// Check if a value is in erasure region
fn is_erased(x: f64, threshold: f64) -> bool {
    if threshold == 0.0 {
        return false;
    }

    if threshold > 0.0 {
        x >= -threshold && x <= threshold
    } else {
        x <= threshold
    }
}

// BG overlap with the same integration + decision logic
#[wasm_bindgen]
pub fn calculate_overlap_bg_improved(
    // Class -1 ("blue"): quiet/impulsive sigmas and impulse prob
    sigma0_1: f64,
    sigma1_1: f64,
    q1: f64,
    amplitude1: f64,
    // Class +1 ("red"): quiet/impulsive sigmas and impulse prob
    sigma0_2: f64,
    sigma1_2: f64,
    q2: f64,
    amplitude2: f64,
    // Decision / integration limits
    threshold: f64,
    x_start: f64,
    x_end: f64,
) -> OverlapResult {
    // Choose step from the "tightest" small sigma, with bounds
    let min_sigma = sigma0_1.min(sigma0_2).min(sigma1_1).min(sigma1_2).max(1e-10);
    let range = x_end - x_start;
    let num_bins = 1000; // reasonable default
    let step = (range / num_bins as f64).max(min_sigma / 100.0).min(0.01);

    let mut blue_flip_area = 0.0;
    let mut red_flip_area = 0.0;
    let mut f1_erasure_area = 0.0;
    let mut f2_erasure_area = 0.0;
    let mut f1_correct_area = 0.0;
    let mut f2_correct_area = 0.0;
    let mut total_f1_mass = 0.0;
    let mut total_f2_mass = 0.0;

    let mut x = x_start;
    while x < x_end {
        let x_next = x + step;
        let dx = step;
        let x_mid = (x + x_next) * 0.5;

        // Trapezoidal averages (evaluate at both ends with BG)
        let f1_curr = bg_pdf(x,      -1.0, sigma0_1, sigma1_1, q1, amplitude1);
        let f1_next = bg_pdf(x_next, -1.0, sigma0_1, sigma1_1, q1, amplitude1);
        let f2_curr = bg_pdf(x,      1.0, sigma0_2, sigma1_2, q2, amplitude2);
        let f2_next = bg_pdf(x_next, 1.0, sigma0_2, sigma1_2, q2, amplitude2);

        let f1_avg = (f1_curr + f1_next) * 0.5;
        let f2_avg = (f2_curr + f2_next) * 0.5;

        let f1_seg = f1_avg * dx;
        let f2_seg = f2_avg * dx;

        total_f1_mass += f1_seg;
        total_f2_mass += f2_seg;

        let in_erasure = is_erased(x_mid, threshold);

        if in_erasure {
            f1_erasure_area += f1_seg;
            f2_erasure_area += f2_seg;
        } else {
            // Compare likelihoods at mid-point (decision by argmax)
            let f1_mid = bg_pdf(x_mid, -1.0, sigma0_1, sigma1_1, q1, amplitude1);
            let f2_mid = bg_pdf(x_mid, 1.0, sigma0_2, sigma1_2, q2, amplitude2);

            if f1_mid > f2_mid {
                // Decide -1
                f1_correct_area += f1_seg;
                red_flip_area   += f2_seg;
            } else {
                // Decide +1
                blue_flip_area  += f1_seg;
                f2_correct_area += f2_seg;
            }
        }

        x = x_next;
    }

    OverlapResult {
        blue_flip_area,
        red_flip_area,
        total_bitflip: blue_flip_area + red_flip_area,
        f1_erasure_area,
        f2_erasure_area,
        total_erasure: f1_erasure_area + f2_erasure_area,
        f1_correct_area,
        f2_correct_area,
        total_correct: f1_correct_area + f2_correct_area,
        total_f1_mass,
        total_f2_mass,
        total_mass: total_f1_mass + total_f2_mass,
    }
}

// Result structure for overlap calculation
#[wasm_bindgen]
pub struct OverlapResult {
    blue_flip_area: f64,
    red_flip_area: f64,
    total_bitflip: f64,
    f1_erasure_area: f64,
    f2_erasure_area: f64,
    total_erasure: f64,
    f1_correct_area: f64,
    f2_correct_area: f64,
    total_correct: f64,
    total_f1_mass: f64,
    total_f2_mass: f64,
    total_mass: f64,
}

#[wasm_bindgen]
impl OverlapResult {
    #[wasm_bindgen(getter)]
    pub fn blue_flip_area(&self) -> f64 { self.blue_flip_area }
    
    #[wasm_bindgen(getter)]
    pub fn red_flip_area(&self) -> f64 { self.red_flip_area }
    
    #[wasm_bindgen(getter)]
    pub fn total_bitflip(&self) -> f64 { self.total_bitflip }
    
    #[wasm_bindgen(getter)]
    pub fn f1_erasure_area(&self) -> f64 { self.f1_erasure_area }
    
    #[wasm_bindgen(getter)]
    pub fn f2_erasure_area(&self) -> f64 { self.f2_erasure_area }
    
    #[wasm_bindgen(getter)]
    pub fn total_erasure(&self) -> f64 { self.total_erasure }
    
    #[wasm_bindgen(getter)]
    pub fn f1_correct_area(&self) -> f64 { self.f1_correct_area }
    
    #[wasm_bindgen(getter)]
    pub fn f2_correct_area(&self) -> f64 { self.f2_correct_area }
    
    #[wasm_bindgen(getter)]
    pub fn total_correct(&self) -> f64 { self.total_correct }
    
    #[wasm_bindgen(getter)]
    pub fn total_f1_mass(&self) -> f64 { self.total_f1_mass }
    
    #[wasm_bindgen(getter)]
    pub fn total_f2_mass(&self) -> f64 { self.total_f2_mass }
    
    #[wasm_bindgen(getter)]
    pub fn total_mass(&self) -> f64 { self.total_mass }
}

// OPTIMIZED: Heavy overlap calculation in Rust
#[wasm_bindgen]
pub fn calculate_overlap_improved(
    sigma1: f64,
    sigma2: f64,
    amplitude1: f64,
    amplitude2: f64,
    threshold: f64,
    x_start: f64,
    x_end: f64,
) -> OverlapResult {
    let step = (sigma1.min(sigma2) / 100.0).min(0.001);
    
    // Initialize accumulators
    let mut blue_flip_area = 0.0;
    let mut red_flip_area = 0.0;
    let mut f1_erasure_area = 0.0;
    let mut f2_erasure_area = 0.0;
    let mut f1_correct_area = 0.0;
    let mut f2_correct_area = 0.0;
    let mut total_f1_mass = 0.0;
    let mut total_f2_mass = 0.0;
    
    let mut x = x_start;
    while x <= x_end {
        let x_next = x + step;
        let dx = step;
        let x_mid = (x + x_next) / 2.0;
        
        // Get function values at current and next points
        let f1_curr = gaussian(x, -1.0, sigma1, amplitude1);
        let f1_next = gaussian(x_next, -1.0, sigma1, amplitude1);
        let f2_curr = gaussian(x, 1.0, sigma2, amplitude2);
        let f2_next = gaussian(x_next, 1.0, sigma2, amplitude2);
        
        // Trapezoidal integration
        let f1_avg = (f1_curr + f1_next) / 2.0;
        let f2_avg = (f2_curr + f2_next) / 2.0;
        
        let f1_segment_area = f1_avg * dx;
        let f2_segment_area = f2_avg * dx;
        
        // Add to total masses
        total_f1_mass += f1_segment_area;
        total_f2_mass += f2_segment_area;
        
        // Check if in erasure region
        let in_erasure = is_erased(x_mid, threshold);
        
        if in_erasure {
            f1_erasure_area += f1_segment_area;
            f2_erasure_area += f2_segment_area;
        } else {
            // Dynamic decision based on which signal is stronger at this point
            let f1_at_mid = gaussian(x_mid, -1.0, sigma1, amplitude1);
            let f2_at_mid = gaussian(x_mid, 1.0, sigma2, amplitude2);
            
            if f1_at_mid > f2_at_mid {
                // f1 (blue) is stronger - classify as signal -1
                f1_correct_area += f1_segment_area;  // Blue signal correctly classified
                red_flip_area += f2_segment_area;    // Red signal misclassified as blue
            } else {
                // f2 (red) is stronger - classify as signal 1
                blue_flip_area += f1_segment_area;   // Blue signal misclassified as red
                f2_correct_area += f2_segment_area;  // Red signal correctly classified
            }
        }
        
        x = x_next;
    }
    
    OverlapResult {
        blue_flip_area,
        red_flip_area,
        total_bitflip: blue_flip_area + red_flip_area,
        f1_erasure_area,
        f2_erasure_area,
        total_erasure: f1_erasure_area + f2_erasure_area,
        f1_correct_area,
        f2_correct_area,
        total_correct: f1_correct_area + f2_correct_area,
        total_f1_mass,
        total_f2_mass,
        total_mass: total_f1_mass + total_f2_mass,
    }
}

// Fast capacity calculation
#[wasm_bindgen]
pub fn calculate_capacity_at_threshold(
    sigma1: f64,
    sigma2: f64,
    amplitude1: f64,
    amplitude2: f64,
    threshold: f64,
    x_start: f64,
    x_end: f64,
) -> f64 {
    let overlap_result = calculate_overlap_improved(
        sigma1, sigma2, amplitude1, amplitude2, threshold, x_start, x_end
    );
    
    let total_mass = overlap_result.total_mass;
    let total_bitflip = overlap_result.total_bitflip;
    let total_erasure = overlap_result.total_erasure;
    
    if total_mass == 0.0 {
        return 0.0;
    }
    
    let erasure_probability = total_erasure / total_mass;
    let live_mass = total_mass - total_erasure;
    let p_conditional = if live_mass > 0.0 { total_bitflip / live_mass } else { 0.0 };
    
    (1.0 - binary_entropy(p_conditional)) * (1.0 - erasure_probability)
}

// Batch capacity curve generation
#[wasm_bindgen]
pub fn generate_capacity_curve_batch(
    sigma1: f64,
    sigma2: f64,
    amplitude1: f64,
    amplitude2: f64,
    x_start: f64,
    x_end: f64,
    num_points: usize,
    max_threshold: f64,
) -> Vec<f64> {
    let mut results = Vec::with_capacity(num_points * 3); // threshold, erasure_prob, capacity

    for i in 0..=num_points {
        let test_threshold = (i as f64 / num_points as f64) * max_threshold;

        let overlap_result = calculate_overlap_improved(
            sigma1, sigma2, amplitude1, amplitude2, test_threshold, x_start, x_end
        );

        let total_mass = overlap_result.total_mass;
        let erasure_probability = if total_mass > 0.0 {
            overlap_result.total_erasure / total_mass
        } else {
            0.0
        };

        let live_mass = total_mass - overlap_result.total_erasure;
        let p_conditional = if live_mass > 0.0 {
            overlap_result.total_bitflip / live_mass
        } else {
            0.0
        };

        let capacity = (1.0 - binary_entropy(p_conditional)) * (1.0 - erasure_probability);

        results.push(test_threshold);
        results.push(erasure_probability);
        results.push(capacity);
    }

    results
}

// Capacity at a single tau for BG
#[wasm_bindgen]
pub fn calculate_capacity_at_threshold_bg(
    sigma0_1: f64, sigma1_1: f64, q1: f64, amplitude1: f64,
    sigma0_2: f64, sigma1_2: f64, q2: f64, amplitude2: f64,
    threshold: f64,
    x_start: f64,
    x_end: f64,
) -> f64 {
    let r = calculate_overlap_bg_improved(
        sigma0_1, sigma1_1, q1, amplitude1,
        sigma0_2, sigma1_2, q2, amplitude2,
        threshold, x_start, x_end
    );

    if r.total_mass == 0.0 {
        return 0.0;
    }
    let p_erase = r.total_erasure / r.total_mass;
    let live = r.total_mass - r.total_erasure;
    let p_cond = if live > 0.0 { r.total_bitflip / live } else { 0.0 };
    (1.0 - binary_entropy(p_cond)) * (1.0 - p_erase)
}

// Batch curve (tau sweep) for BG
#[wasm_bindgen]
pub fn generate_capacity_curve_batch_bg(
    sigma0_1: f64, sigma1_1: f64, q1: f64, amplitude1: f64,
    sigma0_2: f64, sigma1_2: f64, q2: f64, amplitude2: f64,
    x_start: f64,
    x_end: f64,
    num_points: usize,
    max_threshold: f64,
) -> Vec<f64> {
    let mut results = Vec::with_capacity(num_points * 3 + 3); // tau, P_erase, C

    for i in 0..=num_points {
        let tau = (i as f64 / num_points as f64) * max_threshold;

        let r = calculate_overlap_bg_improved(
            sigma0_1, sigma1_1, q1, amplitude1,
            sigma0_2, sigma1_2, q2, amplitude2,
            tau, x_start, x_end
        );
        let total = r.total_mass;
        let p_erase = if total > 0.0 { r.total_erasure / total } else { 0.0 };
        let live = total - r.total_erasure;
        let p_cond = if live > 0.0 { r.total_bitflip / live } else { 0.0 };
        let cap = (1.0 - binary_entropy(p_cond)) * (1.0 - p_erase);

        results.push(tau);
        results.push(p_erase);
        results.push(cap);
    }
    results
}

// Optional: an "effective SNR" line for BG (variance mixture)
// Uses total variance E[σ^2] = (1-q)σ0^2 + qσ1^2
#[wasm_bindgen]
pub fn calculate_snr_capacity_bg(
    sigma0_1: f64, sigma1_1: f64, q1: f64,
    sigma0_2: f64, sigma1_2: f64, q2: f64
) -> f64 {
    // Average the two class variances (both assumed unit signal power by symmetry)
    let var1 = (1.0 - q1) * sigma0_1 * sigma0_1 + q1 * sigma1_1 * sigma1_1;
    let var2 = (1.0 - q2) * sigma0_2 * sigma0_2 + q2 * sigma1_2 * sigma1_2;
    let eff_var = 0.5 * (var1 + var2);
    let snr = if eff_var > 0.0 { 1.0 / eff_var } else { f64::INFINITY };
    0.5 * (1.0 + snr).log2()
}

// Test function to verify WASM is working
#[wasm_bindgen]
pub fn test_wasm() -> String {
    "Hello from Rust and WebAssembly!".to_string()
}

// Initialize function to call when WASM module loads
#[wasm_bindgen(start)]
pub fn main() {
    set_panic_hook();
    console_log!("Gaussian compute WASM module initialized!");
}

// FIXED: TauGraphResult with simplified API
#[wasm_bindgen]
pub struct TauGraphResult {
    // Raw data arrays
    tau_values: Vec<f64>,
    capacity_values: Vec<f64>,
    error_values: Vec<f64>,
    erasure_values: Vec<f64>,
    snr_values: Vec<f64>,  // NEW: Add SNR values array
    
    // Min/max values and their corresponding tau
    min_capacity: f64,
    max_capacity: f64,
    min_error: f64,
    max_error: f64,
    min_erasure: f64,
    max_erasure: f64,
    min_snr: f64,      
    max_snr: f64,      
    
    capacity_min_tau: f64,
    capacity_max_tau: f64,
    error_min_tau: f64,
    error_max_tau: f64,
    erasure_min_tau: f64,
    erasure_max_tau: f64,
    snr_min_tau: f64,  
    snr_max_tau: f64,  
}

#[wasm_bindgen]
impl TauGraphResult {
    // Use direct methods instead of getters for arrays
    #[wasm_bindgen]
    pub fn get_tau_values(&self) -> Vec<f64> { 
        self.tau_values.clone() 
    }
    
    #[wasm_bindgen]
    pub fn get_capacity_values(&self) -> Vec<f64> { 
        self.capacity_values.clone() 
    }
    
    #[wasm_bindgen]
    pub fn get_error_values(&self) -> Vec<f64> { 
        self.error_values.clone() 
    }
    
    #[wasm_bindgen]
    pub fn get_erasure_values(&self) -> Vec<f64> { 
        self.erasure_values.clone() 
    }

     #[wasm_bindgen]
    pub fn get_snr_values(&self) -> Vec<f64> { 
        self.snr_values.clone() 
    }
    
    // Getters for scalar values
    #[wasm_bindgen(getter)]
    pub fn min_capacity(&self) -> f64 { self.min_capacity }
    
    #[wasm_bindgen(getter)]
    pub fn max_capacity(&self) -> f64 { self.max_capacity }
    
    #[wasm_bindgen(getter)]
    pub fn min_error(&self) -> f64 { self.min_error }
    
    #[wasm_bindgen(getter)]
    pub fn max_error(&self) -> f64 { self.max_error }
    
    #[wasm_bindgen(getter)]
    pub fn min_erasure(&self) -> f64 { self.min_erasure }
    
    #[wasm_bindgen(getter)]
    pub fn max_erasure(&self) -> f64 { self.max_erasure }

    #[wasm_bindgen(getter)]
    pub fn min_snr(&self) -> f64 { self.min_snr }

    #[wasm_bindgen(getter)]
    pub fn max_snr(&self) -> f64 { self.max_snr }
    
    #[wasm_bindgen(getter)]
    pub fn capacity_min_tau(&self) -> f64 { self.capacity_min_tau }
    
    #[wasm_bindgen(getter)]
    pub fn capacity_max_tau(&self) -> f64 { self.capacity_max_tau }
    
    #[wasm_bindgen(getter)]
    pub fn error_min_tau(&self) -> f64 { self.error_min_tau }
    
    #[wasm_bindgen(getter)]
    pub fn error_max_tau(&self) -> f64 { self.error_max_tau }
    
    #[wasm_bindgen(getter)]
    pub fn erasure_min_tau(&self) -> f64 { self.erasure_min_tau }
    
    #[wasm_bindgen(getter)]
    pub fn erasure_max_tau(&self) -> f64 { self.erasure_max_tau }

    #[wasm_bindgen(getter)]
    pub fn snr_min_tau(&self) -> f64 { self.snr_min_tau }
    
    #[wasm_bindgen(getter)]
    pub fn snr_max_tau(&self) -> f64 { self.snr_max_tau }
}

// Generate all tau graph data in one call
#[wasm_bindgen]
pub fn generate_tau_graph_data(
    sigma1: f64,
    sigma2: f64,
    amplitude1: f64,
    amplitude2: f64,
    x_start: f64,
    x_end: f64,
    num_points: usize,
    max_threshold: f64,
) -> TauGraphResult {
    let mut tau_values = Vec::with_capacity(num_points + 1);
    let mut capacity_values = Vec::with_capacity(num_points + 1);
    let mut error_values = Vec::with_capacity(num_points + 1);
    let mut erasure_values = Vec::with_capacity(num_points + 1);
    let mut snr_values = Vec::with_capacity(num_points + 1);  // NEW: SNR array
    
    let mut min_capacity = f64::INFINITY;
    let mut max_capacity = f64::NEG_INFINITY;
    let mut min_error = f64::INFINITY;
    let mut max_error = f64::NEG_INFINITY;
    let mut min_erasure = f64::INFINITY;
    let mut max_erasure = f64::NEG_INFINITY;
    let mut min_snr = f64::INFINITY;      // NEW: SNR min/max tracking
    let mut max_snr = f64::NEG_INFINITY;  // NEW: SNR min/max tracking
    
    let mut capacity_min_tau = 0.0;
    let mut capacity_max_tau = 0.0;
    let mut error_min_tau = 0.0;
    let mut error_max_tau = 0.0;
    let mut erasure_min_tau = 0.0;
    let mut erasure_max_tau = 0.0;
    let mut snr_min_tau = 0.0;    
    let mut snr_max_tau = 0.0;    
    
    // Calculate SNR capacity once (it's constant)
    let snr_capacity = calculate_snr_capacity(sigma1, sigma2, amplitude1, amplitude2);
    
    for i in 0..=num_points {
        let test_threshold = (i as f64 / num_points as f64) * max_threshold;
        
        let overlap_result = calculate_overlap_improved(
            sigma1, sigma2, amplitude1, amplitude2, test_threshold, x_start, x_end
        );
        
        let total_mass = overlap_result.total_mass;
        let total_bitflip = overlap_result.total_bitflip;
        let total_erasure = overlap_result.total_erasure;
        
        let error_probability = if total_mass > 0.0 { total_bitflip / total_mass } else { 0.0 };
        let erasure_probability = if total_mass > 0.0 { total_erasure / total_mass } else { 0.0 };
        
        let live_mass = total_mass - total_erasure;
        let p_conditional = if live_mass > 0.0 { total_bitflip / live_mass } else { 0.0 };
        let capacity = (1.0 - binary_entropy(p_conditional)) * (1.0 - erasure_probability);
        
        tau_values.push(test_threshold);
        capacity_values.push(capacity);
        error_values.push(error_probability);
        erasure_values.push(erasure_probability);
        snr_values.push(snr_capacity);  
        
        // Track min/max for capacity, error, erasure (existing logic)
        if capacity < min_capacity {
            min_capacity = capacity;
            capacity_min_tau = test_threshold;
        }
        if capacity > max_capacity {
            max_capacity = capacity;
            capacity_max_tau = test_threshold;
        }
        
        if error_probability < min_error {
            min_error = error_probability;
            error_min_tau = test_threshold;
        }
        if error_probability > max_error {
            max_error = error_probability;
            error_max_tau = test_threshold;
        }
        
        if erasure_probability < min_erasure {
            min_erasure = erasure_probability;
            erasure_min_tau = test_threshold;
        }
        if erasure_probability > max_erasure {
            max_erasure = erasure_probability;
            erasure_max_tau = test_threshold;
        }
        
        // Track min/max for SNR (will be the same value, but track tau range)
        if snr_capacity < min_snr {
            min_snr = snr_capacity;
            snr_min_tau = test_threshold;
        }
        if snr_capacity > max_snr {
            max_snr = snr_capacity;
            snr_max_tau = test_threshold;
        }
    }
    
    TauGraphResult {
        tau_values,
        capacity_values,
        error_values,
        erasure_values,
        snr_values,           
        min_capacity,
        max_capacity,
        min_error,
        max_error,
        min_erasure,
        max_erasure,
        min_snr,              
        max_snr,              
        capacity_min_tau,
        capacity_max_tau,
        error_min_tau,
        error_max_tau,
        erasure_min_tau,
        erasure_max_tau,
        snr_min_tau,          
        snr_max_tau,          
    }
}

#[wasm_bindgen]
pub struct BCHResult {
    success_rate: f64,
    error_rate: f64,
    effective_capacity: f64,
    bch_n: u32,
    bch_k: u32,
    bch_d: u32,
    bch_rate: f64,
}

#[wasm_bindgen]
impl BCHResult {
    #[wasm_bindgen(getter)]
    pub fn success_rate(&self) -> f64 { self.success_rate }
    
    #[wasm_bindgen(getter)]
    pub fn error_rate(&self) -> f64 { self.error_rate }
    
    #[wasm_bindgen(getter)]
    pub fn effective_capacity(&self) -> f64 { self.effective_capacity }
    
    #[wasm_bindgen(getter)]  
    pub fn bch_n(&self) -> u32 { self.bch_n }
    
    #[wasm_bindgen(getter)]
    pub fn bch_k(&self) -> u32 { self.bch_k }
    
    #[wasm_bindgen(getter)]
    pub fn bch_d(&self) -> u32 { self.bch_d }
    
    #[wasm_bindgen(getter)]
    pub fn bch_rate(&self) -> f64 { self.bch_rate }
}

// BCH vs Tau curve result structure
#[wasm_bindgen]
pub struct BCHTauResult {
    tau_values: Vec<f64>,
    success_rates: Vec<f64>,
    error_rates: Vec<f64>,
    effective_capacities: Vec<f64>,
    max_success_rate: f64,      // Remove 'pub' keyword
    max_error_rate: f64,        // Remove 'pub' keyword  
    max_effective_capacity: f64, // Remove 'pub' keyword
    max_tau: f64,               // Remove 'pub' keyword
    bch_n: u32,                 // Remove 'pub' keyword
    bch_k: u32,                 // Remove 'pub' keyword
    bch_d: u32,                 // Remove 'pub' keyword
    bch_rate: f64,              // Remove 'pub' keyword
}

#[wasm_bindgen]
impl BCHTauResult {
    #[wasm_bindgen]
    pub fn get_tau_values(&self) -> Vec<f64> { 
        self.tau_values.clone() 
    }
    
    #[wasm_bindgen]
    pub fn get_success_rates(&self) -> Vec<f64> { 
        self.success_rates.clone() 
    }
    
    #[wasm_bindgen]
    pub fn get_error_rates(&self) -> Vec<f64> { 
        self.error_rates.clone() 
    }
    
    #[wasm_bindgen]
    pub fn get_effective_capacities(&self) -> Vec<f64> { 
        self.effective_capacities.clone() 
    }
    
    // Manual getters for scalar values
    #[wasm_bindgen(getter)]
    pub fn max_success_rate(&self) -> f64 { self.max_success_rate }
    
    #[wasm_bindgen(getter)]
    pub fn max_error_rate(&self) -> f64 { self.max_error_rate }
    
    #[wasm_bindgen(getter)]
    pub fn max_effective_capacity(&self) -> f64 { self.max_effective_capacity }
    
    #[wasm_bindgen(getter)]
    pub fn max_tau(&self) -> f64 { self.max_tau }
    
    #[wasm_bindgen(getter)]
    pub fn bch_n(&self) -> u32 { self.bch_n }
    
    #[wasm_bindgen(getter)]
    pub fn bch_k(&self) -> u32 { self.bch_k }
    
    #[wasm_bindgen(getter)]
    pub fn bch_d(&self) -> u32 { self.bch_d }
    
    #[wasm_bindgen(getter)]
    pub fn bch_rate(&self) -> f64 { self.bch_rate }
}

// Fast logarithmic factorial approximation for large numbers
fn log_factorial(n: u32) -> f64 {
    if n <= 1 {
        return 0.0;
    }
    
    let n_f64 = n as f64;
    
    // Use Stirling's approximation for large n
    if n > 20 {
        n_f64 * n_f64.ln() - n_f64 + 0.5 * (2.0 * PI * n_f64).ln()
    } else {
        // Exact calculation for small n
        (2..=n).map(|i| (i as f64).ln()).sum()
    }
}

// Fast multinomial coefficient calculation using logarithms
fn log_multinomial_coefficient(n: u32, e: u32, s: u32, remaining: u32) -> f64 {
    if e + s + remaining != n || e > n || s > n || remaining > n {
        return f64::NEG_INFINITY; // Invalid, return log(0)
    }
    
    log_factorial(n) - log_factorial(e) - log_factorial(s) - log_factorial(remaining)
}

#[inline]
fn safe_log_pow(p: f64, k: u32) -> f64 {
    // Returns ln(p^k) handling edge cases:
    //  - if k == 0: p^0 = 1 => ln(1) = 0 (even when p == 0)
    //  - if p == 0 and k > 0: term is 0 => ln(0) = -inf (will be ignored in log-sum)
    if k == 0 {
        0.0
    } else if p == 0.0 {
        f64::NEG_INFINITY
    } else {
        (k as f64) * p.ln()
    }
}

// Calculate BCH success probability for given channel parameters
pub fn calculate_bch_success_probability(
    error_prob: f64,
    erasure_prob: f64,
    bch_n: u32,
    bch_d: u32,
) -> f64 {
    // Clamp for safety
    let p = error_prob.max(0.0).min(1.0);
    let e = erasure_prob.max(0.0).min(1.0 - p);
    let c = 1.0 - p - e;

    let mut log_sum = f64::NEG_INFINITY;

    for err in 0..=bch_n {
        // inner limit s <= d-1-2e and s <= n-e
        let max_s_by_d = (bch_d as i32 - 1 - 2 * err as i32).max(-1);
        if max_s_by_d < 0 {
            continue;
        }
        let max_s_len = bch_n - err;
        let max_s = (max_s_by_d as u32).min(max_s_len);

        for era in 0..=max_s {
            let rem = bch_n - err - era;

            // ln multinomial
            let log_comb = log_multinomial_coefficient(bch_n, err, era, rem);
            if !log_comb.is_finite() {
                continue;
            }

            // ln of probability mass with safe handling of 0^0
            let lp = safe_log_pow(p, err)
                + safe_log_pow(e, era)
                + safe_log_pow(c, rem);

            if !lp.is_finite() {
                // This term is exactly zero; skip in log-sum
                continue;
            }

            // log-sum-exp accumulate
            if log_sum == f64::NEG_INFINITY {
                log_sum = log_comb + lp;
            } else {
                let a = log_sum;
                let b = log_comb + lp;
                let m = a.max(b);
                // FIXED: Correct log-sum-exp formula
                log_sum = m + ((a - m).exp() + (b - m).exp()).ln();
            }
        }
    }

    if log_sum == f64::NEG_INFINITY {
        0.0
    } else {
        log_sum.exp().max(0.0).min(1.0)
    }
}

// Calculate single BCH performance at given threshold
#[wasm_bindgen]
pub fn calculate_bch_performance(
    sigma1: f64,
    sigma2: f64,
    amplitude1: f64,
    amplitude2: f64,
    threshold: f64,
    bch_m: u32,
    bch_t: u32,
    x_start: f64,
    x_end: f64,
) -> BCHResult {
    // Calculate BCH parameters
    let bch_n = (1u32 << bch_m) - 1; // 2^m - 1
    let bch_k = if bch_n >= bch_m * bch_t { bch_n - bch_m * bch_t } else { 0 };
    let bch_d = 2 * bch_t + 1;
    let bch_rate = if bch_k > 0 { bch_k as f64 / bch_n as f64 } else { 0.0 };
    
    if bch_k == 0 {
        return BCHResult {
            success_rate: 0.0,
            error_rate: 1.0,
            effective_capacity: 0.0,
            bch_n,
            bch_k,
            bch_d,
            bch_rate,
        };
    }
    
    // Get channel performance at this threshold using existing function
    let overlap_result = calculate_overlap_improved(
        sigma1, sigma2, amplitude1, amplitude2, threshold, x_start, x_end
    );
    
    let total_mass = overlap_result.total_mass;
    let error_probability = if total_mass > 0.0 { 
        overlap_result.total_bitflip / total_mass 
    } else { 
        0.0 
    };
    let erasure_probability = if total_mass > 0.0 { 
        overlap_result.total_erasure / total_mass 
    } else { 
        0.0 
    };
    
    // Calculate BCH success probability
    let success_rate = calculate_bch_success_probability(
        error_probability,
        erasure_probability,
        bch_n,
        bch_d,
    );
    
    let error_rate = 1.0 - success_rate;
    let effective_capacity = bch_rate * success_rate;
    
    BCHResult {
        success_rate,
        error_rate,
        effective_capacity,
        bch_n,
        bch_k,
        bch_d,
        bch_rate,
    }
}

// Generate complete BCH vs Tau curve
#[wasm_bindgen]
pub fn generate_bch_tau_curve(
    sigma1: f64,
    sigma2: f64,
    amplitude1: f64,
    amplitude2: f64,
    bch_m: u32,
    bch_t: u32,
    x_start: f64,
    x_end: f64,
    num_points: usize,
    max_threshold: f64,
) -> BCHTauResult {
    // Calculate BCH parameters
    let bch_n = (1u32 << bch_m) - 1;
    let bch_k = if bch_n >= bch_m * bch_t { bch_n - bch_m * bch_t } else { 0 };
    let bch_d = 2 * bch_t + 1;
    let bch_rate = if bch_k > 0 { bch_k as f64 / bch_n as f64 } else { 0.0 };
    
    let mut tau_values = Vec::with_capacity(num_points + 1);
    let mut success_rates = Vec::with_capacity(num_points + 1);
    let mut error_rates = Vec::with_capacity(num_points + 1);
    let mut effective_capacities = Vec::with_capacity(num_points + 1);
    
    let mut max_success_rate: f64 = 0.0;
    let mut max_error_rate: f64 = 0.0;           // Add this line
    let mut max_effective_capacity: f64 = 0.0;
    
    if bch_k == 0 {
        return BCHTauResult {
            tau_values,
            success_rates,
            error_rates,
            effective_capacities,
            max_success_rate: 1.0,
            max_error_rate: 1.0,                 // Add this line
            max_effective_capacity: 1.0,
            max_tau: max_threshold,
            bch_n,
            bch_k,
            bch_d,
            bch_rate,
        };
    }
    
    for i in 0..=num_points {
        let test_threshold = (i as f64 / num_points as f64) * max_threshold;
        tau_values.push(test_threshold);
        
        // Get channel performance at this threshold
        let overlap_result = calculate_overlap_improved(
            sigma1, sigma2, amplitude1, amplitude2, test_threshold, x_start, x_end
        );
        
        let total_mass = overlap_result.total_mass;
        let error_probability = if total_mass > 0.0 { 
            overlap_result.total_bitflip / total_mass 
        } else { 
            0.0 
        };
        let erasure_probability = if total_mass > 0.0 { 
            overlap_result.total_erasure / total_mass 
        } else { 
            0.0 
        };
        
        // Calculate BCH performance
        let success_rate = calculate_bch_success_probability(
            error_probability,
            erasure_probability,
            bch_n,
            bch_d,
        );
        
        let error_rate = 1.0 - success_rate;
        let effective_capacity = bch_rate * success_rate;
        
        success_rates.push(success_rate);
        error_rates.push(error_rate);
        effective_capacities.push(effective_capacity);
        
        max_success_rate = max_success_rate.max(success_rate);
        max_error_rate = max_error_rate.max(error_rate);           // Add this line
        max_effective_capacity = max_effective_capacity.max(effective_capacity);
    }
    
    max_success_rate = max_success_rate.max(0.1_f64);
    max_error_rate = max_error_rate.max(0.1_f64);                 // Add this line
    max_effective_capacity = max_effective_capacity.max(0.1_f64);
    
    BCHTauResult {
        tau_values,
        success_rates,
        error_rates,
        effective_capacities,
        max_success_rate,
        max_error_rate,                                           
        max_effective_capacity,
        max_tau: max_threshold,
        bch_n,
        bch_k,
        bch_d,
        bch_rate,
    }
}

// Test BCH calculations
#[wasm_bindgen]
pub fn test_bch_calculation() -> String {
    let result = calculate_bch_performance(1.0, 1.0, 1.0, 1.0, 0.5, 4, 2, -5.0, 5.0);
    format!(
        "BCH({}, {}) Test: Success={:.3}, Error={:.3}, Capacity={:.3}",
        result.bch_n, result.bch_k, result.success_rate, result.error_rate, result.effective_capacity
    )
}

#[wasm_bindgen]
pub fn calculate_snr_capacity(sigma1: f64, sigma2: f64, amplitude1: f64, amplitude2: f64) -> f64 {
    // Calculate effective noise variance
    // Use weighted average based on amplitudes for normal mode
    let total_amplitude = amplitude1 + amplitude2;
    let effective_sigma = if total_amplitude > 0.0 {
        (amplitude1 * sigma1 + amplitude2 * sigma2) / total_amplitude
    } else {
        (sigma1 + sigma2) / 2.0
    };
    
    // SNR = P/N where P = 1 (normalized power) and N = σ²
    let snr = 1.0 / (effective_sigma * effective_sigma);
    
    // C(σ²) = 0.5 * log₂(1 + SNR) = 0.5 * log₂(1 + 1/σ²)
    0.5 * (1.0 + snr).log2()
}

#[wasm_bindgen]
pub struct ImpulsiveNoiseParams {
    pub sigma: f64,
    pub amplitude: f64,
    pub x_origin: f64,
}

#[wasm_bindgen]
impl ImpulsiveNoiseParams {
    #[wasm_bindgen(constructor)]
    pub fn new() -> ImpulsiveNoiseParams {
        ImpulsiveNoiseParams {
            sigma: 1.0,
            amplitude: 0.5,
            x_origin: 0.0,
        }
    }
    
    #[wasm_bindgen]
    pub fn randomize(&mut self) {
        // Generate random values within specified ranges
        self.sigma = 0.5 + js_sys::Math::random() * 3.0;     // 0.5 to 3.5
        self.amplitude = 0.2 + js_sys::Math::random() * 1.0; // 0.2 to 1.2
        self.x_origin = -8.0 + js_sys::Math::random() * 16.0; // -8 to 8
    }
}

#[wasm_bindgen]
pub fn generate_impulsive_noise_curve(
    x_start: f64,
    x_end: f64,
    num_points: usize,
    params: &ImpulsiveNoiseParams,
) -> Vec<f64> {
    let mut result = Vec::with_capacity(num_points);
    let dx = (x_end - x_start) / (num_points - 1) as f64;
    
    for i in 0..num_points {
        let x = x_start + i as f64 * dx;
        let exponent = -(x - params.x_origin).powi(2) / (2.0 * params.sigma.powi(2));
        let y = params.amplitude * exponent.exp();
        result.push(y);
    }
    
    result
}

// Color generation function (returns RGB values as a 3-element array)
#[wasm_bindgen]
pub fn get_gradient_color(phase: f64) -> Vec<u8> {
    // Normalize phase to 0-1 range
    let t = (phase.sin() + 1.0) / 2.0;
    
    // Define gradient colors
    let color1 = (65u8, 88u8, 208u8);   // #4158D0
    let color2 = (200u8, 80u8, 192u8);  // #C850C0
    let color3 = (255u8, 204u8, 112u8); // #FFCC70
    
    let (r, g, b) = if t < 0.5 {
        // Interpolate between color1 and color2
        let local_t = t * 2.0;
        (
            (color1.0 as f64 + (color2.0 as f64 - color1.0 as f64) * local_t) as u8,
            (color1.1 as f64 + (color2.1 as f64 - color1.1 as f64) * local_t) as u8,
            (color1.2 as f64 + (color2.2 as f64 - color1.2 as f64) * local_t) as u8,
        )
    } else {
        // Interpolate between color2 and color3
        let local_t = (t - 0.5) * 2.0;
        (
            (color2.0 as f64 + (color3.0 as f64 - color2.0 as f64) * local_t) as u8,
            (color2.1 as f64 + (color3.1 as f64 - color2.1 as f64) * local_t) as u8,
            (color2.2 as f64 + (color3.2 as f64 - color2.2 as f64) * local_t) as u8,
        )
    };
    
    vec![r, g, b]
}