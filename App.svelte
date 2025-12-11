<script>
  import { onMount } from 'svelte';
  import init, {
      gaussian as wasmGaussian,
      test_wasm,
      calculate_overlap_improved as wasmCalculateOverlap,
      calculate_capacity_at_threshold as wasmCalculateCapacity,
      generate_capacity_curve_batch as wasmGenerateCapacityCurve,
      generate_tau_graph_data as wasmGenerateTauGraphData,
      calculate_bch_performance as wasmCalculateBCHPerformance,
      generate_bch_tau_curve as wasmGenerateBCHTauCurve,
      test_bch_calculation as wasmTestBCH,
      calculate_snr_capacity as wasmCalculateSNRCapacity,
      // BG (Bernoulli-Gaussian) functions for proper impulsive noise
      bg_pdf as wasmBgPdf,
      calculate_overlap_bg_improved as wasmCalculateOverlapBG,
      calculate_capacity_at_threshold_bg as wasmCalculateCapacityBG,
      generate_capacity_curve_batch_bg as wasmGenerateCapacityCurveBG,
      calculate_snr_capacity_bg as wasmCalculateSNRCapacityBG,
  } from '../rust-compute/pkg/gaussian_compute.js';
  import Plotly from 'plotly.js-dist-min';
  let sigma1 = 1;
  let sigma2 = 1;
  let amplitude1 = 1;
  let amplitude2 = 1;
  let wasmReady = false;
  let overlapArea = 0;
  let capacityCurveErasureXMax = 1; // Store actual max erasure probability
  let capacityCurveCapacityYMax = 1; // Store actual max capacity
  let plotDiv;
  let stepSize = 0.1; // Default step size for both sigma & amplitude
  let threshold = 0; // Default threshold value (tau)
  let errorProbability = 0; // Pe - bit flip probability
  let erasureProbability = 0; // Pc - erasure probability
  let showNegativeTauErasure = false;
  let blueOverlapComponent = 0; // For tracking signal -1 component (blue fill)
  let redOverlapComponent = 0;  // For tracking signal 1 component (red fill)
  let correctProbability = 0; // Pc - correct probability
  let topCurveArea = 0; // Area of the top curve
  let topCurveAreaRed = 0;
  let topCurveAreaBlue = 0;
  let scaleBEC = false;  // false means show BEC tiny; true scales it to normal size
  let scaleImpBIEEC = false; // false means show Impulsive BIEEC tiny; true scales it to normal size
  let pcImp = 0;
  let peImp = 0;
  let epsLowerImp = 0;
  let epsUpperImp = 0;
  let pcImpWidth = 0;
  let peImpWidth = 0;
  let epsLowerImpWidth = 0;
  let epsUpperImpWidth = 0;
  let showImpulsiveCapacityGraph = false;
  let impulsiveCapacityMode = 'with_upper'; // 'with_upper' or 'no_upper'
  let impulsiveCapacityPoints = [];
  let impulsiveCapacityNoUpperPoints = [];
  let impulsiveCapacityXMax = 20;
  let impulsiveCapacityYMax = 1;
  let impulsiveCapacityUpdateTimeout = null;
  let impulsiveCapacityMinPoint = null;
  let impulsiveCapacityMaxPoint = null;
  let impulsiveCapacityBaseXMax = 20;
  let impulsiveCapacityFinalXMax = 20;
  let q = 0.1;  // Default value for q in impulsive noise model
  let impulsiveCapacityOperatingPoint = { x: 50, y: 170, capacity: 0, capacityWithUpper: 0, capacityNoUpper: 0 };
  let correctBECBlue = 0;
  let correctBECRed = 0;
  let bitflipBlueComponent = 0;
  let bitflipRedComponent = 0;
  let erasureBlueComponent = 0;
  let erasureRedComponent = 0;
  let bitflipBlueComponentOfTotal = 0;
  let bitflipRedComponentOfTotal = 0;
  let bitflipBlueComponentOfBlue = 0;
  let bitflipRedComponentOfRed = 0;
  let erasureBlueComponentOfTotal = 0;
  let erasureRedComponentOfTotal = 0;
  let erasureBlueComponentOfBlue = 0;
  let erasureRedComponentOfRed = 0;
  let totalBitflip = 0;
  let totalErasure = 0;
  let correctBlueComponentOfBlue = 0;
  let correctRedComponentOfRed = 0;
  let tooltipVisible = false;
  let tooltipText = '';
  let tooltipX = 0;
  let tooltipY = 0;
  let autoAdjustX = false;
  let showMiniBreakdown = false;
  let correctBlueComponentOfTotal = 0;
  let correctRedComponentOfTotal = 0;
  let showChannelCapacity = false;
  let currentCapacity = 0;
  let totalArea = 0;           // Sum of individual curve areas  
  let totalAreaBlue = 0;       // Blue individual curve area
  let totalAreaRed = 0;        // Red individual curve area
  let correctArea = 0;         // Envelope area 
  let correctAreaBlue = 0;     // Blue component of envelope
  let correctAreaRed = 0;      // Red component of envelope
  let intrinsicErrorProbability = 0;   // For capacity curve (fixed when τ=0)
  let intrinsicErasureProbability = 0; // For capacity curve (varies with τ)
  let baselineP = null; 
  let showCapacityVsError = true; // Toggle for the NEW graph
  let capacityVsErrorCurvePoints = []; // Separate curve points for the new graph
  let xStart = -5; // Initial x-axis range
  let xEnd = 5;
  let mode = 'normal'; // 'normal' or 'baseline'
  let currentExplanationIndex = 0;
  let isScrolling = false;
  let capacityVsErrorXMax = 1; // updated dynamically
  let capacityVsErrorYMax = 1;
  let capacityCurveMinPoint = null;
  let capacityCurveMaxPoint = null;
  let capacityVsErrorMinPoint = null;
  let capacityVsErrorMaxPoint = null;
  let updateTimeout = null;
  let isUpdating = false;
  let pendingUpdate = false;
  let capacityCurvePoints = [];
  let capacityGraphNeedsUpdate = false;
  let capacityUpdateTimeout = null;
  let showTauGraph = false;
  let tauGraphMode = 'capacity'; // 'capacity', 'error', 'erasure'
  let tauGraphPoints = [];
  let tauGraphYMax = 1;
  let tauGraphUpdateTimeout = null;
  let tauGraphXMax = 20; 
  let tauGraphMinPoint = null;
  let tauGraphMaxPoint = null;
  let tauOperatingPoint = { x: 50, y: 170 };
  let showBCH = false;
  let bchM = 4;
  let bchT = 2;
  let bchN, bchK, bchD, bchRate;
  let bchSuccessRate = 0;
  let bchErrorRate = 0;
  let bchEffectiveCapacity = 0;
  let bchGraphUpdateTimeout = null;
  let bchGraphXMax = 20; // Dynamic X-axis maximum for BCH graph
  let bchBaseXMax = 20;  // Base relevant range (algorithmic)
  let bchFinalXMax = 20; // Final display range (expanded for tau visibility)
  let bchGraphData = { 
    tauValues: [], 
    successRates: [], 
    errorRates: [], 
    effectiveCapacities: [], 
    maxSuccessRate: 1, 
    maxEffectiveCapacity: 1, 
    maxTau: 20,
    baseXMax: 20,
    finalXMax: 20
};
let bchSuccessPoints = [];
let bchErrorPoints = [];
let bchCapacityPoints = [];
let bchOperatingPoints = { success: null, error: null, capacity: null };
let bchGraphMode = 'success'; 
let bchSuccessMinPoint = null;
let bchSuccessMaxPoint = null;
let bchErrorMinPoint = null;
let bchErrorMaxPoint = null;
let bchCapacityMinPoint = null;
let bchCapacityMaxPoint = null;
let showSNRCurve = true; // Toggle for SNR curve visibility
let snrCurvePoints = []; // Store SNR curve points
let impulsiveNoiseMode = false;
let impulsiveNoiseParams = {
    sigma: 1.0,
    amplitude: 0.5,
    xOrigin: 0.0,
    colorPhase: 0
};
let animationFrameId = null;
// BERNOULLI-GAUSSIAN (BG) IMPULSIVE NOISE PARAMETERS
// The BG model uses variance mixture: (1-q)·N(μ, σ₀²) + q·N(μ, σ₁²)
// Parameter mapping:
//   - q: impulse probability (unchanged)
//   - impulsiveK: variance amplification factor (σ₁ = impulsiveK × σ₀)
//   - σ₀ (quiet/small variance) = sigma
//   - σ₁ (impulsive/large variance) = impulsiveK × sigma
// This replaces the old mean-jitter (±kσ) model with proper variance mixing
let impulsiveK = 3.0;  // Default: impulsive variance is 3× larger than quiet variance
let currentXAxis = 'tau'; // 'tau' or 'alpha'
let alphaThreshold = 20;
let showImpulsive3d = false;
let show3dSurface = true;  // Toggle for 3D surface
let show2dHeatmap = false; // Toggle for 2D heatmap
let impulsive3dPolicy = 'with_upper'; // 'with_upper' or 'no_upper'
let impulsive3dUpdateTimeout = null;
let impulsive3dData = null;
let showImpulsiveBCH = false;
let impulsiveBchM = 4;
let impulsiveBchT = 2;
let impulsiveBchN, impulsiveBchK, impulsiveBchD, impulsiveBchRate;
let impulsiveBchSuccessRate = 0;
let impulsiveBchErrorRate = 0;
let impulsiveBchEffectiveCapacity = 0;
let impulsiveBchGraphUpdateTimeout = null;
let impulsiveBchGraphXMax = 20;
let impulsiveBchBaseXMax = 20;
let impulsiveBchFinalXMax = 20;
let impulsiveBchGraphData = { 
    tauValues: [], 
    successRates: [], 
    errorRates: [], 
    effectiveCapacities: [], 
    maxSuccessRate: 1, 
    maxEffectiveCapacity: 1, 
    maxTau: 20,
    baseXMax: 20,
    finalXMax: 20
};
let impulsiveBchSuccessPoints = [];
let impulsiveBchErrorPoints = [];
let impulsiveBchCapacityPoints = [];
let impulsiveBchOperatingPoints = { success: null, error: null, capacity: null };
let impulsiveBchGraphMode = 'success';
let impulsiveBchSuccessMinPoint = null;
let impulsiveBchSuccessMaxPoint = null;
let impulsiveBchErrorMinPoint = null;
let impulsiveBchErrorMaxPoint = null;
let impulsiveBchCapacityMinPoint = null;
let impulsiveBchCapacityMaxPoint = null;
let impulsiveBchPolicy = 'with_upper';

  
  $: lineColor = calculateLineColor(erasureProbability);
  $: disclaimerText = mode === 'normal'
    ? '⚠️ Disclaimer: Non-equal variance calculations are under review and being verified.'
    : mode === 'impulsive'
    ? '⚠️👾🌀 Impulsive noise model: Bernoulli-Gaussian (BG) variance mixture. If s is the transmitted signal, the received signal is r = s + n, where n ∼ (1-q)·N(0, σ₀²) + q·N(0, σ₁²). The noise alternates between quiet state (σ₀) with probability (1-q) and impulsive state (σ₁ = k·σ₀) with probability q.'
    : '';
  $: lineWidth = calculateLineWidth(erasureProbability);
  $: correctBlueStyle = getLineStyle(correctBECBlue);
  $: correctRedStyle = getLineStyle(correctBECRed);
  $: erasureBlueStyle = getLineStyle(erasureBlueComponent);
  $: erasureRedStyle = getLineStyle(erasureRedComponent);
  $: flipBlueStyle = getLineStyle(bitflipBlueComponent);
  $: flipRedStyle = getLineStyle(bitflipRedComponent);
  $: showEllipsesX = capacityVsErrorXMax > 0.99;
  $: showEllipsesY = capacityVsErrorYMax > 0.99;

 $: currentOperatingPoint = {
    x: 50 + intrinsicErasureProbability * 200,  // Always use direct 0-1 scaling for erasure
    y: capacityCurveCapacityYMax > 0 ? 
       170 - (currentCapacity / capacityCurveCapacityYMax) * 120 : 
       170 - currentCapacity * 120  // Fallback if not set yet
};

  $: {
  if (sigma1 || sigma2) {
    autoAdjustX = true;
    // Use debounced update instead of immediate
    debouncedUpdatePlot();
  }
}
  $: dynamicCapacityGradient = createDynamicCapacityGradient(correctBlueComponentOfTotal, correctRedComponentOfTotal);
  $: errorOperatingPoint = {
    x: 50 + (intrinsicErrorProbability / Math.max(capacityVsErrorXMax, 0.001)) * 200,    // Scale using actual max
    y: 170 - (currentCapacity / Math.max(capacityVsErrorYMax, 0.001)) * 120              // Scale using actual max
  };
 $: {
  if (mode === 'baseline') {
    amplitude1 = 1;
    amplitude2 = 1;
    sigma2 = sigma1;
    // Use debounced update
    debouncedUpdatePlot();
  }
}
$: {
  if (showChannelCapacity && (mode === 'baseline' || mode === 'normal')) {
    console.log('🔁 Forcing capacity graph update due to mode change:', mode);
    capacityGraphNeedsUpdate = true;
    debouncedCapacityUpdate();
  }
}


$: {
  if (showChannelCapacity && (capacityCurvePoints.length === 0 || capacityVsErrorCurvePoints.length === 0)) {
    // Force a parameter update to trigger capacity graph generation
    const currentSigma1 = sigma1;
    sigma1 = currentSigma1; // This assignment will trigger the reactive chain
    capacityGraphNeedsUpdate = true;
    debouncedCapacityUpdate();
  }
}
$: {
  if (showTauGraph && threshold !== undefined) {
    debouncedTauUpdate();
    tauOperatingPoint = calculateTauOperatingPoint();
  }
}
$: {
  if (showBCH && bchM && bchT) {
    console.log(`🔄 Reactive BCH parameter change detected: m=${bchM}, t=${bchT}`);
    updateBCHParametersWithGraph();
  }
}

$: {
  if (showTauGraph && (tauGraphXMax || tauGraphYMax)) {
    tauOperatingPoint = calculateTauOperatingPoint();
  }
}

$: {
  if (showTauGraph && (currentCapacity || errorProbability || erasureProbability)) {
    tauOperatingPoint = calculateTauOperatingPoint();
  }
}

$: {
  if (showTauGraph && (sigma1 || sigma2 || amplitude1 || amplitude2)) {
    debouncedTauUpdate();
  }
}

$: {
  if (bchM || bchT) {
    updateBCHParameters();
  }
}

$: {
  if (showBCH && (errorProbability || erasureProbability)) {
    calculateBCHPerformance();
  }
}

$: {
  if (showBCH && (sigma1 || sigma2 || amplitude1 || amplitude2 || threshold || bchM || bchT)) {
    debouncedBCHGraphUpdate();
  }
}

$: {
  if (showBCH && (bchGraphData.tauValues.length === 0 || !bchSuccessMinPoint)) {
    // FIXED: Force immediate initialization when BCH is first enabled
    console.log('🚀 Initializing BCH graph data immediately...');
    bchGraphData = generateBCHvsTauData(sigma1, sigma2, amplitude1, amplitude2, bchM, bchT);
    bchSuccessPoints = convertBCHDataToSVGPoints(bchGraphData, 'success');
    bchErrorPoints = convertBCHDataToSVGPoints(bchGraphData, 'error');
    bchCapacityPoints = convertBCHDataToSVGPoints(bchGraphData, 'capacity');
    bchOperatingPoints = calculateBCHOperatingPoint(bchGraphData);
    console.log('🎯 BCH immediate initialization complete');
  }
}

$: {
  if (showImpulsiveCapacityGraph && mode === 'impulsive') {
    debouncedImpulsiveCapacityUpdate();
    impulsiveCapacityOperatingPoint = calculateImpulsiveCapacityOperatingPoint();
  }
}

$: {
  if (showImpulsiveCapacityGraph && mode === 'impulsive' && (sigma1 || sigma2 || amplitude1 || amplitude2)) {
    debouncedImpulsiveCapacityUpdate();
  }
}


$: {
  if (mode === 'impulsive' && (sigma1 || sigma2 || amplitude1 || amplitude2 || threshold)) {
    if (showImpulsiveCapacityGraph) {
      debouncedImpulsiveCapacityUpdate();
    }
  }
}
$: {
    if (showImpulsiveCapacityGraph && mode === 'impulsive' && threshold !== undefined) {
        // Force operating point calculation
        debouncedImpulsiveCapacityUpdate();
        impulsiveCapacityOperatingPoint = calculateImpulsiveCapacityOperatingPoint();
    }
}
$: {
  if (showImpulsiveCapacityGraph && mode === 'impulsive' && q !== undefined) {
    debouncedImpulsiveCapacityUpdate();
  }
}



$: {
  if (showImpulsiveCapacityGraph && mode === 'impulsive' && impulsiveK !== undefined) {
    debouncedImpulsiveCapacityUpdate();
  }
}

$: {
  if (showImpulsiveCapacityGraph && mode === 'impulsive' && currentXAxis !== undefined) {
    debouncedImpulsiveCapacityUpdate();
  }
}
// Force update when currentXAxis changes
$: currentXAxis, showImpulsiveCapacityGraph && mode === 'impulsive' && debouncedImpulsiveCapacityUpdate();

$: impulsiveGraphData = generateImpulsiveCapacityData(
    sigma1,
    sigma2,
    amplitude1,
    amplitude2,
    q,
    impulsiveK
);

$: {
  if (mode === 'impulsive') {
    // Call the JS function with the current parameters
    const result = calculateImpulsiveBIEEC_JS(sigma1, threshold, alphaThreshold, q, impulsiveK);

    // Update state variables from the result
    pcImp = result.pc_imp;
    peImp = result.pe_imp;
    epsLowerImp = result.eps_lower_imp;
    epsUpperImp = result.eps_upper_imp;

    // Update the line widths for the diagram
    pcImpWidth = calculateLineWidth(pcImp);
    peImpWidth = calculateLineWidth(peImp);
    epsLowerImpWidth = calculateLineWidth(epsLowerImp);
    epsUpperImpWidth = calculateLineWidth(epsUpperImp);
  }
}

$: {
  if (showImpulsiveCapacityGraph && mode === 'impulsive' && alphaThreshold !== undefined) {
    debouncedImpulsiveCapacityUpdate();
  }
}


$: {
  if (showImpulsive3d && mode === 'impulsive') {
    debouncedImpulsive3dUpdate();
  }
}

$: {
  if (showImpulsive3d && mode === 'impulsive' && (sigma1 || q || impulsiveK || impulsive3dPolicy)) {
    debouncedImpulsive3dUpdate();
  }
}

$: {
  if (showImpulsiveBCH && (impulsiveBchM || impulsiveBchT)) {
    console.log(`🔄 Reactive Impulsive BCH parameter change detected: m=${impulsiveBchM}, t=${impulsiveBchT}`);
    updateImpulsiveBCHParametersWithGraph();
  }
}

$: {
  if (showImpulsiveBCH && (sigma1 || sigma2 || amplitude1 || amplitude2 || threshold || alphaThreshold || q || impulsiveK || impulsiveBchPolicy)) {
    debouncedImpulsiveBCHGraphUpdate();
  }
}

$: {
  if (showImpulsiveBCH && (impulsiveBchM || impulsiveBchT)) {
    updateImpulsiveBCHParameters();
  }
}

$: {
  if (showImpulsiveBCH && (errorProbability || erasureProbability || q || impulsiveK)) {
    calculateImpulsiveBCHPerformance();
  }
}

$: {
  if (showImpulsiveBCH && (impulsiveBchGraphData.tauValues.length === 0 || !impulsiveBchSuccessMinPoint)) {
    console.log('🚀 Initializing Impulsive BCH graph data immediately...');
    impulsiveBchGraphData = generateImpulsiveBCHvsTauData(sigma1, sigma2, amplitude1, amplitude2, q, impulsiveK, impulsiveBchM, impulsiveBchT, impulsiveBchPolicy);
    impulsiveBchSuccessPoints = convertImpulsiveBCHDataToSVGPoints(impulsiveBchGraphData, 'success');
    impulsiveBchErrorPoints = convertImpulsiveBCHDataToSVGPoints(impulsiveBchGraphData, 'error');
    impulsiveBchCapacityPoints = convertImpulsiveBCHDataToSVGPoints(impulsiveBchGraphData, 'capacity');
    impulsiveBchOperatingPoints = calculateImpulsiveBCHOperatingPoint(impulsiveBchGraphData);
    console.log('🎯 Impulsive BCH immediate initialization complete');
  }
}


// END OF REACTIVE DECLARATIONS
// END OF REACTIVE DECLARATIONS
// END OF REACTIVE DECLARATIONS

function getCurrentTauValue() {
    switch (tauGraphMode) {
        case 'capacity':
            return currentCapacity;
        case 'error':
            return errorProbability;
        case 'erasure':
            return erasureProbability;
        case 'snr':
            return calculateSNRCapacity(sigma1, sigma2, amplitude1, amplitude2);
        default:
            return 0;
    }
}

// Function to toggle tau graph and disable channel capacity
function toggleTauGraph() {
  showTauGraph = !showTauGraph;
  if (showTauGraph) {
    showChannelCapacity = false; // Disable channel capacity when tau graph is enabled
    debouncedTauUpdate();
  }
}

// Function to toggle channel capacity and disable tau graph
function toggleChannelCapacity() {
  showChannelCapacity = !showChannelCapacity;
  if (showChannelCapacity) {
    showTauGraph = false; // Disable tau graph when channel capacity is enabled
    debouncedCapacityUpdate();
  }
}

// Function to debounce tau graph update
function debouncedTauUpdate() {
  debouncedTauUpdateWithSNR();
}

// FIXED: Complete solution for operating point movement

// 1. FIXED: Operating point calculation function with better debugging
function calculateTauOperatingPoint() {
  // Get fresh scaling values with debugging
  const xMax = tauGraphXMax || 20;
  const yMax = tauGraphYMax || 1;
  const currentValue = getCurrentTauValue();
  
  const point = {
    x: 50 + (threshold / xMax) * 200,
    y: 170 - (currentValue / yMax) * 120
  };
  
  // Debug output every time
  console.log(`🎯 Operating Point: threshold=${threshold.toFixed(2)}, value=${currentValue.toFixed(3)}, xMax=${xMax.toFixed(2)}, yMax=${yMax.toFixed(3)} → (${point.x.toFixed(1)}, ${point.y.toFixed(1)})`);
  
  return point;
}

function generateTauGraphWithSNR(sigma1, sigma2, amplitude1, amplitude2, mode, includeSNR = false) {
  const N = 50;
  const maxThreshold = 20;
  
  const window = {
    xStart: xStart,
    xEnd: xEnd
  };
  
  if (wasmReady) {
    console.log('Using WASM for tau graph generation with SNR overlay support');
    
    try {
      const wasmResult = wasmGenerateTauGraphData(
        sigma1, sigma2, amplitude1, amplitude2, 
        window.xStart, window.xEnd, N, maxThreshold
      );
      
      const tauValues = wasmResult.get_tau_values();
      let yValues, globalMaxValue, minPoint, maxPoint;
      
      // Get the primary curve data based on mode
      switch (mode) {
        case 'capacity':
          yValues = wasmResult.get_capacity_values();
          globalMaxValue = wasmResult.max_capacity;
          minPoint = { value: wasmResult.min_capacity, tau: wasmResult.capacity_min_tau };
          maxPoint = { value: wasmResult.max_capacity, tau: wasmResult.capacity_max_tau };
          break;
        case 'error':
          yValues = wasmResult.get_error_values();
          globalMaxValue = wasmResult.max_error;
          minPoint = { value: wasmResult.min_error, tau: wasmResult.error_min_tau };
          maxPoint = { value: wasmResult.max_error, tau: wasmResult.error_max_tau };
          break;
        case 'erasure':
          yValues = wasmResult.get_erasure_values();
          globalMaxValue = wasmResult.max_erasure;
          minPoint = { value: wasmResult.min_erasure, tau: wasmResult.erasure_min_tau };
          maxPoint = { value: wasmResult.max_erasure, tau: wasmResult.erasure_max_tau };
          break;
      }
      
      // Get SNR values if needed
      let snrValues = null;
      let snrMaxValue = 0;
      if (includeSNR && mode === 'capacity') {
        snrValues = wasmResult.get_snr_values();
        snrMaxValue = wasmResult.max_snr;
        // Adjust global max to accommodate both curves
        globalMaxValue = Math.max(globalMaxValue, snrMaxValue);
      }
      
      // Calculate ranges (same logic as before)
      let lastRelevantTau = 0;
      let previousValue = null;
      const stabilityThreshold = 0.001;
      
      for (let i = 0; i < yValues.length; i++) {
        const currentValue = yValues[i];
        if (previousValue !== null) {
          const change = Math.abs(currentValue - previousValue);
          if (change > stabilityThreshold) {
            lastRelevantTau = tauValues[i];
          }
        }
        previousValue = currentValue;
      }
      
      const baseXMax = Math.max(0.5, lastRelevantTau * 1.1);
      let finalXMax = threshold <= baseXMax ? baseXMax : threshold * 1.15;
      
      tauGraphXMax = finalXMax;
      tauGraphYMax = globalMaxValue > 0 ? globalMaxValue : 1;
      
      // Generate primary curve points
      const pts = [];
      for (let i = 0; i < tauValues.length; i++) {
        const tau = tauValues[i];
        const value = yValues[i];
        
        if (tau <= finalXMax) {
          pts.push({
            x: 50 + (tau / finalXMax) * 200,
            y: 170 - (value / globalMaxValue) * 120,
            tau: tau,
            value: value
          });
        }
      }
      
      // Generate SNR curve points if needed
      if (includeSNR && mode === 'capacity' && snrValues) {
        snrCurvePoints = [];
        for (let i = 0; i < tauValues.length; i++) {
          const tau = tauValues[i];
          const snrValue = snrValues[i];
          
          if (tau <= finalXMax) {
            snrCurvePoints.push({
              x: 50 + (tau / finalXMax) * 200,
              y: 170 - (snrValue / globalMaxValue) * 120,
              tau: tau,
              value: snrValue
            });
          }
        }
      } else {
        snrCurvePoints = [];
      }
      
      // Set min/max points for primary curve
      tauGraphMinPoint = {
        tau: minPoint.tau,
        value: minPoint.value,
        x: 50 + (minPoint.tau / finalXMax) * 200,
        y: 170 - (minPoint.value / globalMaxValue) * 120
      };
      
      tauGraphMaxPoint = {
        tau: maxPoint.tau,
        value: maxPoint.value,
        x: 50 + (maxPoint.tau / finalXMax) * 200,
        y: 170 - (maxPoint.value / globalMaxValue) * 120
      };
      
      return pts;
      
    } catch (error) {
      console.error('❌ WASM tau graph generation failed:', error);
      return generateTauGraph_JS(sigma1, sigma2, amplitude1, amplitude2, mode);
    }
    
  } else {
    console.log('⚠️ Using JS fallback for tau graph generation');
    return generateTauGraph_JS(sigma1, sigma2, amplitude1, amplitude2, mode);
  }
}

// Update the existing generateTauGraph function to use the new version
function generateTauGraph(sigma1, sigma2, amplitude1, amplitude2, mode) {
  const includeSNR = showSNRCurve && mode === 'capacity' && mode === 'baseline';
  return generateTauGraphWithSNR(sigma1, sigma2, amplitude1, amplitude2, mode, includeSNR);
}

function toggleSNRCurve() {
  showSNRCurve = !showSNRCurve;
  if (showTauGraph && tauGraphMode === 'capacity') {
    debouncedTauUpdate();
  }
}

function debouncedTauUpdateWithSNR() {
  if (tauGraphUpdateTimeout) {
    clearTimeout(tauGraphUpdateTimeout);
  }
  
  tauGraphUpdateTimeout = setTimeout(() => {
    if (showTauGraph) {
      console.log('🚀 Updating tau graph with SNR overlay support...');
      
      // Check if we should include SNR curve
      const includeSNR = showSNRCurve && tauGraphMode === 'capacity' && mode === 'baseline';
      
      // Generate new curve data with potential SNR overlay
      tauGraphPoints = generateTauGraphWithSNR(sigma1, sigma2, amplitude1, amplitude2, tauGraphMode, includeSNR);
      
      // Force operating point recalculation
      setTimeout(() => {
        tauOperatingPoint = calculateTauOperatingPoint();
        console.log('🎯 Real-time operating point update with SNR overlay');
      }, 5);
    }
  }, 15);
}

// FIXED: JS fallback with same corrected min/max logic
function generateTauGraph_JS(sigma1, sigma2, amplitude1, amplitude2, mode) {
  const N = 50;
  const maxThreshold = 20;
  
  const window = {
    xStart: xStart,
    xEnd: xEnd
  };
  
  if (mode === 'snr') {
    const snrCapacity = calculateSNRCapacity(sigma1, sigma2, amplitude1, amplitude2);
    
    // Create horizontal line across tau range at the SNR capacity level
    const pts = [];
    for (let i = 0; i <= N; i++) {
      const tau = (i / N) * maxThreshold;
      pts.push({
        x: 50 + (tau / maxThreshold) * 200,
        y: 170 - (snrCapacity / snrCapacity) * 120, // Always at 100% of Y-axis since SNR is the max
        tau: tau,
        value: snrCapacity
      });
    }
    
    // FIXED: For SNR mode, set proper scaling
    tauGraphXMax = maxThreshold;
    tauGraphYMax = snrCapacity; // Set Y-axis max to SNR capacity
    
    // FIXED: For SNR mode, min and max are the same (horizontal line)
    tauGraphMinPoint = {
      tau: 0,
      value: snrCapacity,
      x: 50,
      y: 170 - (snrCapacity / snrCapacity) * 120 // At 100% of Y-axis
    };
    
    tauGraphMaxPoint = {
      tau: maxThreshold,
      value: snrCapacity,
      x: 250, // Right side
      y: 170 - (snrCapacity / snrCapacity) * 120 // At 100% of Y-axis
    };
    
    console.log(`📊 SNR Upper Bound: ${snrCapacity.toFixed(4)} bits/symbol (theoretical maximum - independent of τ)`);
    
    return pts;
  }

  const thresholds = [];
  for (let i = 0; i <= N; i++) {
    thresholds.push((i / N) * maxThreshold);
  }
  
  const rawPoints = [];
  let lastRelevantTau = 0;
  let previousValue = null;
  const stabilityThreshold = 0.001;
  
  // Calculate values for each threshold using SAME method as operating point
  for (const testThreshold of thresholds) {
    const result = calculateCapacityAtThreshold(sigma1, sigma2, amplitude1, amplitude2, testThreshold, window);
    
    let yValue;
    switch (mode) {
      case 'capacity':
        yValue = result.capacity;
        break;
      case 'error':
        yValue = result.errorProbability;
        break;
      case 'erasure':
        yValue = result.erasureProbability;
        break;
      default:
        yValue = 0;
    }
    
    rawPoints.push({
      tau: testThreshold,
      value: yValue
    });
    
    if (previousValue !== null) {
      const change = Math.abs(yValue - previousValue);
      if (change > stabilityThreshold) {
        lastRelevantTau = testThreshold;
      }
    }
    previousValue = yValue;
  }
  
  const baseXMax = Math.max(0.5, lastRelevantTau * 1.1);
  
  let finalXMax;
  if (threshold <= baseXMax) {
    finalXMax = Math.max(baseXMax, 1.0);
  } else {
    finalXMax = threshold * 1.15;
  }
  
  if (baseXMax < 1.0) {
    finalXMax = Math.max(finalXMax, 1.5);
  }
  
  tauGraphXMax = finalXMax;
  
  // Find global max for Y scaling
  let globalMaxValue = -Infinity;
  for (const point of rawPoints) {
    if (point.value > globalMaxValue) {
      globalMaxValue = point.value;
    }
  }
  
  tauGraphYMax = globalMaxValue > 0 ? globalMaxValue : 1;
  
  // Find min/max within BASE RANGE ONLY
  let dynamicMinValue = Infinity;
  let dynamicMaxValue = -Infinity;
  let dynamicMinPoint = null;
  let dynamicMaxPoint = null;
  
  // Generate all curve points using final display range
  const pts = [];
  for (const point of rawPoints) {
    if (point.tau <= finalXMax) {
      pts.push({
        x: 50 + (point.tau / finalXMax) * 200,
        y: 170 - (point.value / globalMaxValue) * 120,
        tau: point.tau,
        value: point.value
      });
    }
    
    // Only consider points within BASE RANGE for min/max
    if (point.tau <= baseXMax) {
      if (point.value < dynamicMinValue) {
        dynamicMinValue = point.value;
        dynamicMinPoint = {
          tau: point.tau,
          value: point.value,
          x: 50 + (point.tau / finalXMax) * 200,
          y: 170 - (point.value / globalMaxValue) * 120
        };
      }
      if (point.value > dynamicMaxValue) {
        dynamicMaxValue = point.value;
        dynamicMaxPoint = {
          tau: point.tau,
          value: point.value,
          x: 50 + (point.tau / finalXMax) * 200,
          y: 170 - (point.value / globalMaxValue) * 120
        };
      }
    }
  }
  
  tauGraphMinPoint = dynamicMinPoint;
  tauGraphMaxPoint = dynamicMaxPoint;
  
  console.log(`📊 JS: Base range: ${baseXMax.toFixed(2)}, Display range: ${finalXMax.toFixed(2)}, Min/Max from base range only`);
  
  return pts;
}



function getTauGraphCurveGradient() {
  return dynamicCapacityGradient; // Use the existing signal-based gradient
}

function getTauGraphColor(mode) {
    switch (mode) {
        case 'capacity':
            return '#FF6600'; // Orange
        case 'error':
            return '#C850C0'; // Purple
        case 'erasure':
            return '#00FF26'; // Green
        case 'snr':
            return '#fa8072'; // Light Salmon - for theoretical upper bound
        default:
            return '#FF6600';
    }
}

function toggleMode(newMode) {
  if (mode !== newMode) {
    mode = newMode;
  } else {
    // Force reactivity even if mode hasn't changed
    mode = '';
    setTimeout(() => mode = newMode, 0);
  }
}



function debouncedCapacityUpdate() {
   if (capacityUpdateTimeout) {
      clearTimeout(capacityUpdateTimeout);
   }

   capacityUpdateTimeout = setTimeout(() => {
      if (showChannelCapacity) {
         console.log(`🚀 Updating capacity graphs due to mode = ${mode}...`);
         capacityCurvePoints = generateCapacityCurve_Fixed01(sigma1, sigma2, amplitude1, amplitude2, xStart, xEnd);
         capacityVsErrorCurvePoints = generateCapacityVsErrorCurve(sigma1, sigma2, amplitude1, amplitude2, xStart, xEnd);

         // Force update y-axis scale values here, ensuring they are never zero
         const maxCapacityCurve = Math.max(...capacityCurvePoints.map(p => p.capacity ?? 0));
      capacityCurveCapacityYMax = maxCapacityCurve > 0 ? maxCapacityCurve : 1;

      const maxCapacityVsError = Math.max(...capacityVsErrorCurvePoints.map(p => p.capacity ?? 0));
      capacityVsErrorYMax = maxCapacityVsError > 0 ? maxCapacityVsError : 1;

         console.log('📊 Updated Y-axis maxes: capacityCurveCapacityYMax =', capacityCurveCapacityYMax.toFixed(4), 'capacityVsErrorYMax =', capacityVsErrorYMax.toFixed(4));

         capacityGraphNeedsUpdate = false;
      }
   }, 50);
}



function scrollToExplanations() {
  const explanationsSection = document.querySelector('.explanation-box');
  if (explanationsSection) {
    explanationsSection.scrollIntoView({ 
      behavior: 'smooth',
      block: 'start'
    });
    
    // Optional: Add a subtle highlight effect when scrolled to
    explanationsSection.style.boxShadow = '0 0 20px rgba(196, 80, 192, 0.3)';
    setTimeout(() => {
      explanationsSection.style.boxShadow = '';
    }, 2000);
  }
}

// Optional: Hide the help button when explanations are visible
function checkExplanationsVisibility() {
  const explanationsSection = document.querySelector('.explanation-box');
  const helpButton = document.querySelector('.floating-help-button');
  
  if (explanationsSection && helpButton) {
    const rect = explanationsSection.getBoundingClientRect();
    const isVisible = rect.top < window.innerHeight && rect.bottom > 0;
    
    if (isVisible) {
      helpButton.classList.add('hidden');
    } else {
      helpButton.classList.remove('hidden');
    }
  }
}

// Add scroll listener to hide/show button based on explanations visibility
if (typeof window !== 'undefined') {
  window.addEventListener('scroll', checkExplanationsVisibility);
  window.addEventListener('resize', checkExplanationsVisibility);
}


const explanationContent = [
  {
      title: "Understanding Error and Erasure in Noisy Communication",
      content: `
      <p>Communication systems are fundamental in our modern-day society, from deep-space probes to 5G networks, but there is a key issue present fundamentally at all levels, that being that they must transmit information over noisy channels. But not all noise is equal. Sometimes the receiver misinterprets a bit (a <strong>bit flip</strong>), and sometimes the received signal is so distorted it becomes undecidable (an <strong>erasure</strong>). This interactive tool explores those two key failure modes.</p>

      <p>At its core, the system models signals as <strong>Gaussian probability distributions</strong>, a common assumption in communication theory due to the Central Limit Theorem. Each signal (e.g., binary -1 or +1) is distorted by noise, which spreads it out across the x-axis. This spreading is controlled by the <strong>σ (sigma)</strong> parameter, which represents the noise standard deviation, and the <strong>amplitude</strong>, which governs signal strength. The higher the noise or the closer the signals, the more they overlap—creating <strong>ambiguity at the receiver</strong>.</p>

      <p>In advanced systems, especially those encountering <strong>impulsive noise</strong> or time-varying conditions (e.g., satellite fading, underwater acoustics, or wireless interference), decoding with high certainty becomes challenging. Rather than risk undetected bit flips, many systems opt to <strong>erase</strong> uncertain signals, essentially flagging them for retransmission or error correction. This trade-off is central to the design of soft-decision decoders, LDPC codes, and neural demodulators.</p>

      <p>This tool helps you dynamically explore the optimal <strong>erasure threshold τ (tau)</strong>, a boundary that marks incoming signals near zero as "too ambiguous to decide." You can adjust τ to <strong>maximize correct decisions while minimizing catastrophic bit flips</strong>. The impact is visualized in real-time through the graphs and probability breakdowns.</p>

      <p><strong>Why is this important?</strong> Because the decision to flip or erase affects both reliability and capacity. This tool makes those trade-offs visible and tunable. In the construction of anything ranging from error correction theory, AI-enhanced modems, or a debugging system for a real-world RF system, understanding these relationships is essential for robust and efficient communication.</p>
      `
  },
  {
    title: "Main Graph",
    content: `
      <p>The main graph visualizes two overlapping Gaussian distributions representing signal values of -1 (blue) and +1 (red) after passing through a noisy channel. By adjusting each signal's <strong>noise σ (sigma)</strong> and <strong>amplitude</strong>, users can control the spread and intensity of each distribution, directly influencing how much they overlap. The <strong>erasure threshold τ (tau)</strong> slider sets a region around the center, x = 0, where incoming values are treated as ambiguous and thus <span class="color-chip green"></span> <strong>erased</strong>.</p>
      
      <p>This setup simulates a communication channel with both bit flips and erasures. As overlap between the curves increases, <span class="color-chip blue"></span> and <span class="color-chip red"></span> bit flip regions grow; meaning the receiver is more likely to mistake one signal for the other. This interactive tool is useful for analyzing trade-offs in error correction, erasure coding, and signal separation under noise, especially when designing systems like soft-decision decoders or neural modulation schemes.</p>

      <p><strong>Trackpad Navigation:</strong></p>
      <ul>
        <li>Zoom: Ctrl/Cmd + Scroll OR Zoom Motion (centered on mouse)</li>
        <li>Pan: Scroll left/right</li>
        <li>Adjust sliders: Hover over a slider and scroll/swipe</li>
        <li>Click legend: Toggle components visually without adjusting logic</li>
      </ul>
      
      <div class="formula-explanation">
        <p><strong>Bit Flip Probability (Pe):</strong> P<sub>e</sub> = ∫<sub>τ</sub><sup>∞</sup> f<sub>1</sub>(x) dx + ∫<sub>-∞</sub><sup>-τ</sup> f<sub>2</sub>(x) dx</p>
        <p><strong>Erasure Probability (Pc):</strong> P<sub>c</sub> = ∫<sub>-τ</sub><sup>τ</sup> f<sub>1</sub>(x) dx + ∫<sub>-τ</sub><sup>τ</sup> f<sub>2</sub>(x) dx</p>
      </div>  
        <p class="color-key"><span class="color-chip blue"></span> <strong>Blue-Purple fill:</strong> &nbsp; Overlap area where Signal -1 is not affected by erasure and bit flip occurs</p>
        <p class="color-key"><span class="color-chip red"></span> <strong>Red-Purple fill:</strong> &nbsp; Overlap area where Signal 1 is not affected by erasure and bit flip occurs</p>
        <p class="color-key"><span class="color-chip green"></span> <strong>Green fill:</strong> &nbsp; Erasure region left of τ & right of -τ</p>
      
    `
  },
  {
    title: "Channel Capacity Graph",
    content: `
      <p>The Channel Capacity graph shows how the theoretical maximum information transmission rate varies with system parameters. The capacity is calculated using the formula <strong>C = (1 - H(p)) × (1 - ε)</strong>, where H(p) is the binary entropy function and ε is the erasure probability.</p>
      
      <p>The graph can display two different relationships:</p>
      <ul>
        <li><strong>Capacity vs Error:</strong> Shows how capacity decreases as bit flip error probability increases, with the x-axis representing error probability (0 to 1)</li>
        <li><strong>Capacity vs Erasure:</strong> Shows how capacity decreases as erasure probability increases, with the x-axis representing erasure probability (0 to 1)</li>
      </ul>
      
      <p>The <span style="color: #00FF00;">green</span> / <span style="color: #C850C0;">purple</span>  operating point indicates your current system configuration. The gradient coloring of the curve reflects the dominant signal contribution:</p>
      <ul>
        <li><span class="color-chip blue"></span> <strong>Blue gradient:</strong> Signal -1 dominates the correct classifications</li>
        <li><span class="color-chip red"></span><strong>Red gradient:</strong> Signal +1 dominates the correct classifications</li>
        <li><span class="color-chip purple"></span><strong>Purple gradient:</strong> Balanced contribution from both signals</li>
      </ul>
      
      <p>This visualization helps optimize threshold settings by showing the capacity cost of different erasure strategies versus allowing more bit flip errors.</p>
    `
  },
  {
    title: "Binary Input Error & Erasure Channel (BIEEC)",
    content: `
      <p>The Binary Input Error & Erasure Channel diagram provides a per-signal breakdown showing the fate of each input signal (-1 and +1) through the noisy channel. This visualization helps understand how each signal type contributes to the overall system performance.</p>
      
      <p><strong>Connection Lines represent probabilities:</strong></p>
      <ul>
        <li><span class="color-chip blue"></span><strong>Blue straight lines:</strong> Correct reception of -1 signals</li>
        <li><span class="color-chip red"></span><strong>Red straight lines:</strong> Correct reception of +1 signals</li>
        <li><span class="color-chip green"></span><strong>Green diagonal lines:</strong> Erasure events (signal becomes ambiguous)</li>
        <li><span class="color-chip purple"></span><strong>Purple diagonal lines:</strong> Bit flip errors (signal misclassified)</li>
      </ul>
      
      <p>Line thickness corresponds to probability magnitude - thicker lines indicate higher probability events. Lines disappear when probabilities drop below 0.1% for visual clarity.</p>
      
      <p>The three output states are:</p>
      <ul>
        <li><span class="color-chip blue"></span><strong>-1 Out:</strong> Receiver decides the signal was -1</li>
        <li><span class="color-chip green"></span><strong>? Erased:</strong> Receiver marks the signal as ambiguous/erased</li>
        <li><span class="color-chip red"></span><strong>+1 Out:</strong> Receiver decides the signal was +1</li>
      </ul>
      
      <p>This representation is particularly useful for understanding asymmetric channels where the two signals have different noise characteristics or amplitudes.</p>
    `
  },
  {
    title: "Classification Probabilities",
    content: `
      <p>This section breaks down the overall system performance into detailed probability components, showing both total joint probabilities and per-signal breakdowns.</p>
      
      <p><strong>Total Joint Probabilities:</strong></p>
      <ul>
        <li><strong>Correct Probability:</strong> Overall likelihood of correct signal reception</li>
        <li><strong>Bit Flip Probability:</strong> Overall likelihood of signal misclassification</li>
        <li><strong>Erasure Probability:</strong> Overall likelihood of signal erasure</li>
      </ul>
      
      <p>Each total probability is further decomposed into its blue and red signal constituents, showing how much each original signal type contributes to the overall performance metric.</p>
      
      <p><strong>Per-Signal Analysis:</strong></p>
      <ul>
        <li><span class="color-chip blue"></span><strong>Blue Signal:</strong> What happens to signals originally sent as -1</li>
        <li><span class="color-chip red"></span><strong>Red Signal:</strong> What happens to signals originally sent as +1</li>
      </ul>
      
      <p>The per-signal percentages sum to 100% for each signal type, showing the complete fate distribution. This analysis reveals:</p>
      <ul>
        <li>Signal-specific vulnerabilities (which signal is more prone to errors)</li>
        <li>Asymmetric channel effects</li>
        <li>Optimization opportunities for threshold adjustment</li>
      </ul>
      
      <p>Understanding these breakdowns is crucial for designing error correction codes and optimizing system parameters for specific signal characteristics.</p>
    `
  },
  {
    title: "Probability Bars",
    content: `
      <p>The probability bars provide an intuitive visual representation of how signals are distributed across the three possible outcomes: correct reception, erasure, and bit flip errors.</p>
      
      <p><strong>Bar Visualization:</strong></p>
      <ul>
        <li><span class="color-chip green"></span><strong>Green sections:</strong> Correct signal reception</li>
        <li><span class="color-chip yellow"></span><strong>Yellow sections:</strong> Erased signals (ambiguous, marked for retransmission)</li>
        <li><span class="color-chip red"></span><strong>Red sections:</strong> Bit flip errors (incorrect but confident decisions)</li>
      </ul>
      
      <p><strong>Three Bar Types:</strong></p>
      <ul>
        <li><span class="color-chip white"></span><strong>Total Probability Bar:</strong> Overall system performance across all signals</li>
        <li><span class="color-chip blue"></span><strong>Blue Signal Bar:</strong> Performance specific to -1 input signals</li>
        <li><span class="color-chip red"></span><strong>Red Signal Bar:</strong> Performance specific to +1 input signals</li>
      </ul>
      
      <p>The animated gradients help draw attention to the different probability components, making it easy to:</p>
      <ul>
        <li>Identify which signal type is more problematic</li>
        <li>Understand the trade-off between errors and erasures</li>
        <li>Optimize threshold settings for balanced performance</li>
      </ul>
      
      <p><strong>Philosophy:</strong> Erasures are generally preferable to bit flip errors because erasures can be detected and corrected through retransmission or error correction coding, while undetected bit flips cause incorrect decisions. However, it is key to find the sweetspot for both depending on your system hence this tool.</p>
    `
  },
  {
    title: "Area Calculations",
    content: `
      <p>The area calculations provide the mathematical foundation underlying all probability computations, showing how geometric areas under the Gaussian curves translate to communication system performance.</p>
      
      <p><strong>Key Area Types:</strong></p>
      <ul>
        <li><strong>Overlap Area:</strong> Total area where signals can be confused (bit flip potential)</li>
        <li><strong>Total Area:</strong> Sum of individual signal curve areas (total signal energy)</li>
        <li><strong>Correct Area:</strong> Total area where signals are correctly classified</li>
      </ul>
      
      <p><strong>Color-Coded Components:</strong></p>
      <ul>
        <li><span class="color-chip blue"></span><strong>Blue components:</strong> Areas associated with the -1 signal</li>
        <li><span class="color-chip red"></span><strong>Red components:</strong> Areas associated with the +1 signal</li>
      </ul>
      
      <p><strong>Mathematical Relationships:</strong></p>
      <ul>
        <li>Probabilities = Areas / Total Area</li>
        <li>Correct Area = Total Area - Overlap Area - Erasure Area</li>
        <li>All component areas sum to their respective totals</li>
      </ul>
      
      <p>These calculations use numerical integration with dynamic step sizing to ensure accuracy across different signal parameters. The integration window automatically adjusts based on signal spread to capture the complete probability distributions.</p>
      
      <p>Understanding these area relationships helps in:</p>
      <ul>
        <li>Validating probability calculations</li>
        <li>Optimizing integration parameters</li>
        <li>Debugging system behavior</li>
        <li>Developing theoretical models</li>
      </ul>
    `
  },
  {
    title: "Error Correction Codes (ECC)",
    content: `
      <p>How can we send data reliably over a noisy channel? The core idea behind <strong>Error Correction Codes (ECC)</strong> is to add carefully structured <strong>redundancy</strong> to the original data. Instead of sending just your message bits (information), you send a longer string called a <strong>codeword</strong> that contains both the information and extra check bits.</p>

      <p>Imagine you want to send the number "0". If you just send "0" and noise changes it to "1", the receiver has no way of knowing an error occurred. But if you send "000", the receiver might get "010". They can immediately spot the error and guess that the intended digit was "0". This is a simple <strong>repetition code</strong>, a basic form of ECC.</p>

      <p>More advanced codes, like the BCH codes in this tool, use complex mathematics to create this redundancy in a much more efficient way. This is measured by the <strong>Code Rate (R)</strong>, defined as:</p>
      <div class="formula-explanation">
        <p>R = k / n = (Number of Information Bits) / (Total Codeword Bits)</p>
      </div>
      <p>A high code rate (e.g., R = 0.9) is efficient but less robust. A low code rate (e.g., R = 0.5) is very robust but sends less information for the same number of total bits. Choosing the right code is a fundamental trade-off between reliability and efficiency.</p>
    `
  },
  {
  title: "BCH Code Error Correction",
  content: `
    <p>BCH (Bose-Chaudhuri-Hocquenghem) codes are a class of cyclic error-correcting codes that can correct multiple random error patterns. </p>
    
    <p><strong>Key BCH Parameters:</strong></p>
    <ul>
      <li><strong>m:</strong> Galois field parameter (field size = 2^m)</li>
      <li><strong>t:</strong> Error correction capability (number of errors the code can correct)</li>
      <li><strong>n = 2^m - 1:</strong> Block length (total number of bits per codeword)</li>
      <li><strong>k = n - mt:</strong> Information bits (actual data bits per codeword)</li>
      <li><strong>d = 2t + 1:</strong> Minimum distance (determines error correction capability)</li>
    </ul>
    
    <p><strong>Decoding Rule:</strong> BCH codes can successfully decode if <strong>2e + s ≤ d - 1</strong>, where:</p>
    <ul>
      <li><strong>e:</strong> Number of error events (bit flips)</li>
      <li><strong>s:</strong> Number of erasure events</li>
      <li><strong>d:</strong> Minimum distance of the code</li>
    </ul>
    
    <p>The success rate is calculated by summing over all combinations of errors and erasures that satisfy the decoding condition, weighted by their probabilities from the channel model.</p>
    
    <p><strong>Trade-offs:</strong></p>
    <ul>
      <li><strong>Higher t:</strong> Better error correction but lower code rate (less efficient)</li>
      <li><strong>Higher m:</strong> Longer blocks, potentially better performance but more complex</li>
      <li><strong>Code Rate R = k/n:</strong> Fraction of bits that carry information</li>
    </ul>
    
    <p>The effective capacity combines the channel capacity with BCH coding efficiency, showing the practical information rate achievable with error correction.</p>
  `
  },
  {
    title: "Impulsive Noise Mode",
    content: `
      <p>The standard channel model assumes <strong>Gaussian noise</strong> which is a steady, predictable "hiss". However, many real-world channels are afflicted by <strong>Impulsive Noise</strong>: short, high-energy bursts of interference. Think of lightning strikes, automotive ignition systems, or faulty power lines creating spikes in a radio signal. a "BOOM"</p>
      
      <p>This tool models a simplified impulsive channel where the received signal <strong>r</strong>  is:</p>
      <div class="formula-explanation">
        <p>r = s + n + A</p>
      </div>
      <p>Here, <strong>s</strong> is the signal, <strong>n</strong> is the normal Gaussian noise, and <strong>A</strong> is the impulse. With a probability of <strong>q</strong>, an impulse occurs. When it does, it has a large amplitude defined by <strong>k</strong>, a multiple of the background noise level <strong>σ</strong>.</p>
      
      <p>This creates a new challenge. A simple erasure threshold <strong>τ</strong> might not be enough to catch these massive deviations. The Impulsive Noise mode therefore introduces a second, outer erasure threshold, <strong>α (alpha)</strong>. The strategy becomes:</p>
      <ul>
        <li>Signals near the center (within ±τ) are erased due to ambiguity from background / base noise.</li>
        <li>Signals far from the center (outside ±α) are erased because they are likely corrupted by a powerful impulse.</li>
        <li>Signals in between are decoded as usual.</li>
      </ul>
      <p>This mode lets you explore the trade-offs in designing a robust system that can defend against two very different types of noise simultaneously.</p>
    `
  }
];


function handleModeChange() {
  showTauGraph = false;
  showChannelCapacity = false;
  scaleBEC = false;
  scaleImpBIEEC = false;
  showBCH = false;
  showImpulsiveCapacityGraph = false;
  showImpulsive3d = false;
  if (mode === 'baseline') {
    // Set baseline conditions
    amplitude1 = 1;
    amplitude2 = 1;
    sigma2 = sigma1; // Sync sigmas
    impulsiveNoiseMode = false; // Disable impulsive noise
  } else if (mode === 'impulsive') {
    // Enable impulsive noise mode
    impulsiveNoiseMode = true;
    // Start animation if not already running
    if (!animationFrameId) {
      updateImpulsiveNoiseAnimation();
    }
  } else if (mode === 'normal') {
    // Normal mode - disable impulsive noise
    impulsiveNoiseMode = false;
    // Stop animation
    if (animationFrameId) {
      cancelAnimationFrame(animationFrameId);
      animationFrameId = null;
    }
  }

  if (showTauGraph) {
    console.log('🔄 Mode changed - forcing immediate tau graph update with Y-axis rescaling');
    
    // Clear existing tau graph data
    tauGraphPoints = [];
    tauGraphYMax = 1;
    
    // Force immediate regeneration
    tauGraphPoints = generateTauGraphWithSNR(sigma1, sigma2, amplitude1, amplitude2, tauGraphMode, showSNRCurve && tauGraphMode === 'capacity' && mode === 'baseline');
    
    // Force operating point recalculation
    setTimeout(() => {
      tauOperatingPoint = calculateTauOperatingPoint();
    }, 5);
  }

  // Always update plot when mode changes
  updatePlot();
}


function updateExplanationContent() {
  const explanationTitle = document.querySelector('.explanation-title');
  const explanationBody = document.querySelector('.explanation-body');
  const leftArrow = document.querySelector('.explanation-nav.left');
  const rightArrow = document.querySelector('.explanation-nav.right');
  const dots = document.querySelectorAll('.explanation-dot');
  
  if (explanationTitle && explanationBody) {
    explanationTitle.textContent = explanationContent[currentExplanationIndex].title;
    explanationBody.innerHTML = explanationContent[currentExplanationIndex].content;
  }
  
  // Update arrow visibility
  if (leftArrow && rightArrow) {
    leftArrow.style.opacity = currentExplanationIndex > 0 ? '0.8' : '0';
    rightArrow.style.opacity = currentExplanationIndex < explanationContent.length - 1 ? '0.8' : '0';
  }
  
  // Update dots
  dots.forEach((dot, index) => {
    if (index === currentExplanationIndex) {
      dot.classList.add('active');
    } else {
      dot.classList.remove('active');
    }
  });
}

function debouncedUpdatePlot() {
    if (updateTimeout) {
        clearTimeout(updateTimeout);
    }
    
    updateTimeout = setTimeout(() => {
        if (!isUpdating) {
            updatePlot();
        } else {
            pendingUpdate = true;
        }
    }, 50); // Wait 50ms after user stops moving sliders
}

function fastPreviewUpdate() {
    if (isUpdating) return;
    
    const startTime = performance.now();
    
    // Only calculate the main overlap - no curves, no capacity graphs
    const calculationWindow = { xStart: xStart, xEnd: xEnd };
    
    console.log('⚡ Fast preview starting...');
    
    const overlapResult = wasmReady ? 
        wasmCalculateOverlap(sigma1, sigma2, amplitude1, amplitude2, threshold, calculationWindow.xStart, calculationWindow.xEnd) :
        calculateCorrectOverlapImprovedWithWindow_JS(sigma1, sigma2, amplitude1, amplitude2, threshold, calculationWindow);
    
    // Quick update of key variables (without plot rendering or capacity graphs)
    if (wasmReady) {
        blueOverlapComponent = overlapResult.blue_flip_area;
        redOverlapComponent = overlapResult.red_flip_area;
        totalBitflip = overlapResult.total_bitflip;
        totalErasure = overlapResult.total_erasure;
        
        const totalMass = overlapResult.total_mass;
        errorProbability = totalMass > 0 ? totalBitflip / totalMass : 0;
        erasureProbability = totalMass > 0 ? totalErasure / totalMass : 0;
        correctProbability = 1 - errorProbability - erasureProbability;
        
        // Update per-signal components
        const totalF1Mass = overlapResult.total_f1_mass;
        const totalF2Mass = overlapResult.total_f2_mass;
        
        bitflipBlueComponent = totalF1Mass > 0 ? overlapResult.blue_flip_area / totalF1Mass : 0;
        bitflipRedComponent = totalF2Mass > 0 ? overlapResult.red_flip_area / totalF2Mass : 0;
        erasureBlueComponent = totalF1Mass > 0 ? overlapResult.f1_erasure_area / totalF1Mass : 0;
        erasureRedComponent = totalF2Mass > 0 ? overlapResult.f2_erasure_area / totalF2Mass : 0;
        correctBECBlue = totalF1Mass > 0 ? overlapResult.f1_correct_area / totalF1Mass : 0;
        correctBECRed = totalF2Mass > 0 ? overlapResult.f2_correct_area / totalF2Mass : 0;
        
        // Calculate capacity
        const liveMass = totalMass - totalErasure;
        const p_conditional = liveMass > 0 ? totalBitflip / liveMass : 0;
        currentCapacity = (1 - binaryEntropy(p_conditional)) * (1 - erasureProbability);
        
        // Update component ratios
        bitflipBlueComponentOfTotal = totalBitflip > 0 ? overlapResult.blue_flip_area / totalBitflip : 0;
        bitflipRedComponentOfTotal = totalBitflip > 0 ? overlapResult.red_flip_area / totalBitflip : 0;
        erasureBlueComponentOfTotal = totalErasure > 0 ? overlapResult.f1_erasure_area / totalErasure : 0;
        erasureRedComponentOfTotal = totalErasure > 0 ? overlapResult.f2_erasure_area / totalErasure : 0;
        
        const totalCorrect = overlapResult.total_correct;
        correctBlueComponentOfTotal = totalCorrect > 0 ? overlapResult.f1_correct_area / totalCorrect : 0;
        correctRedComponentOfTotal = totalCorrect > 0 ? overlapResult.f2_correct_area / totalCorrect : 0;
        
        // Update intrinsic probabilities for capacity calculations
        intrinsicErrorProbability = errorProbability;
        intrinsicErasureProbability = erasureProbability;
        
        // Update derived calculations
        bitflipBlueComponentOfBlue = bitflipBlueComponent;
        bitflipRedComponentOfRed = bitflipRedComponent;
        erasureBlueComponentOfBlue = erasureBlueComponent;
        erasureRedComponentOfRed = erasureRedComponent;
        correctBlueComponentOfBlue = 1 - bitflipBlueComponent - erasureBlueComponent;
        correctRedComponentOfRed = 1 - bitflipRedComponent - erasureRedComponent;
        
        // Mark capacity graphs for update but don't update them now
        capacityGraphNeedsUpdate = true;
    }
    
    const endTime = performance.now();
    console.log(`⚡ Fast preview update: ${(endTime - startTime).toFixed(1)}ms`);
    
    // Schedule capacity graph update separately
    if (showChannelCapacity) {
        debouncedCapacityUpdate();
    }
}

function navigateExplanation(direction) {
  if (isScrolling) return;
  
  const newIndex = currentExplanationIndex + direction;
  if (newIndex >= 0 && newIndex < explanationContent.length) {
    isScrolling = true;
    currentExplanationIndex = newIndex;
    updateExplanationContent();
    
    // Reset scrolling flag after animation
    setTimeout(() => {
      isScrolling = false;
    }, 300);
  }
}

function goToExplanation(index) {
  if (isScrolling || index === currentExplanationIndex) return;
  
  isScrolling = true;
  currentExplanationIndex = index;
  updateExplanationContent();
  
  setTimeout(() => {
    isScrolling = false;
  }, 300);
}

// Add scroll detection for explanation box
function handleExplanationScroll(event) {
  if (isScrolling) return;
  
  const explanationBox = event.target.closest('.explanation-box');
  if (!explanationBox) return;
  
  const scrollLeft = explanationBox.scrollLeft;
  const scrollWidth = explanationBox.scrollWidth;
  const clientWidth = explanationBox.clientWidth;
  const scrollPercent = scrollLeft / (scrollWidth - clientWidth);
  
  // Show arrows when in the last 30% of either side
  const leftArrow = explanationBox.querySelector('.explanation-nav.left');
  const rightArrow = explanationBox.querySelector('.explanation-nav.right');
  
  if (leftArrow && rightArrow) {
    leftArrow.style.opacity = (scrollPercent > 0.7 && currentExplanationIndex > 0) ? '0.8' : '0';
    rightArrow.style.opacity = (scrollPercent < 0.3 && currentExplanationIndex < explanationContent.length - 1) ? '0.8' : '0';
  }
}

// Initialize explanation content on mount
function initializeExplanation() {
  updateExplanationContent();
}


function calculateCapacityAtThreshold(sigma1, sigma2, amplitude1, amplitude2, threshold, window) {
    // Use the corrected overlap calculation
    const overlapResult = calculateCorrectOverlapImprovedWithWindow(
        sigma1, sigma2, amplitude1, amplitude2, threshold, window
    );
    
    // Calculate total masses using the same window and method as the overlap calculation
    const step = Math.min(0.001, Math.min(sigma1, sigma2) / 100);
    let totalF1Mass = 0, totalF2Mass = 0;
    
    for (let x = window.xStart; x <= window.xEnd; x += step) {
        const f1 = gaussian(x, -1, sigma1, amplitude1);
        const f2 = gaussian(x, 1, sigma2, amplitude2);
        totalF1Mass += f1 * step;
        totalF2Mass += f2 * step;
    }
    const totalMass = totalF1Mass + totalF2Mass;
    
    // Calculate probabilities
    const totalBitflip = overlapResult.totalBitflip;
    const totalErasure = overlapResult.totalErasure;
    const errorProbability = totalMass > 0 ? totalBitflip / totalMass : 0;
    const erasureProbability = totalMass > 0 ? totalErasure / totalMass : 0;
    const liveMass = totalMass - totalErasure;
    const p_conditional = liveMass > 0 ? totalBitflip / liveMass : 0;
    
    // Calculate capacity
    const capacity = (1 - binaryEntropy(p_conditional)) * (1 - erasureProbability);
    
    return {
        capacity,
        errorProbability,
        erasureProbability,
        p_conditional,
        totalMass,
        overlapResult
    };
}


function calculateDynamicWindow(sigma1, sigma2, amplitude1, amplitude2) {
    // Use much wider bounds to capture extremely wide distributions
    // 5-sigma rule captures 99.99994% of the distribution
    const sigma1Bound = sigma1 * 5;
    const sigma2Bound = sigma2 * 5;
    
    // Extend window to cover both signals plus extra margin
    const leftBound = Math.min(-1 - sigma1Bound, -1 - sigma2Bound) - 2;
    const rightBound = Math.max(1 + sigma1Bound, 1 + sigma2Bound) + 2;
    
    return { xStart: leftBound, xEnd: rightBound };
}

function calculateCorrectOverlapImprovedWithWindow(sigma1, sigma2, amplitude1, amplitude2, threshold, window) {
    if (wasmReady) {
        console.log(' Using WASM for overlap calculation');
        const result = wasmCalculateOverlap(
            sigma1, sigma2, amplitude1, amplitude2, threshold, 
            window.xStart, window.xEnd
        );
        
        // Convert WASM result to JS format
        return {
            blueFlipArea: result.blue_flip_area,
            redFlipArea: result.red_flip_area,
            totalBitflip: result.total_bitflip,
            f1ErasureArea: result.f1_erasure_area,
            f2ErasureArea: result.f2_erasure_area,
            totalErasure: result.total_erasure,
            f1CorrectArea: result.f1_correct_area,
            f2CorrectArea: result.f2_correct_area,
            totalCorrect: result.total_correct,
            totalF1Mass: result.total_f1_mass,
            totalF2Mass: result.total_f2_mass,
            totalMass: result.total_mass,
            intersections: [], // You can implement this if needed
            decisionBoundary: 0, // You can implement this if needed
            integrationWindow: window
        };
    } else {
        console.log('⚠️ Using JS fallback for overlap calculation');
        // Your existing JS implementation
        return calculateCorrectOverlapImprovedWithWindow_JS(sigma1, sigma2, amplitude1, amplitude2, threshold, window);
    }
}

function calculateCorrectOverlapImprovedWithWindow_JS(sigma1, sigma2, amplitude1, amplitude2, threshold, window) {
    const step = Math.min(0.001, Math.min(sigma1, sigma2) / 100);
    
    // Generate extended value arrays using the provided window
    const xValues = [];
    const f1Values = [];
    const f2Values = [];
    
    for (let x = window.xStart; x <= window.xEnd; x += step) {
        xValues.push(x);
        f1Values.push(gaussian(x, -1, sigma1, amplitude1));
        f2Values.push(gaussian(x, 1, sigma2, amplitude2));
    }
    
    // Initialize accumulators
    let blueFlipArea = 0;
    let redFlipArea = 0;
    let f1ErasureArea = 0;
    let f2ErasureArea = 0;
    let f1CorrectArea = 0;
    let f2CorrectArea = 0;
    
    // Find intersections for debugging/display purposes
    const intersections = findIntersectionsAlgebraicImproved(sigma1, sigma2, amplitude1, amplitude2);
    
    // Integrate using trapezoidal rule with DYNAMIC decision boundary
    for (let i = 0; i < xValues.length - 1; i++) {
        const x = xValues[i];
        const xNext = xValues[i + 1];
        const dx = xNext - x;
        const xMid = (x + xNext) / 2;
        
        // Get function values and compute segment areas
        const f1Avg = (f1Values[i] + f1Values[i + 1]) / 2;
        const f2Avg = (f2Values[i] + f2Values[i + 1]) / 2;
        
        const f1SegmentArea = f1Avg * dx;
        const f2SegmentArea = f2Avg * dx;
        
        // Check if in erasure region
        const inErasure = isErased(xMid, threshold);
        
        if (inErasure) {
            f1ErasureArea += f1SegmentArea;
            f2ErasureArea += f2SegmentArea;
        } else {
            // CORRECTED: Dynamic decision based on which signal is stronger at this point
            const f1AtMid = gaussian(xMid, -1, sigma1, amplitude1);
            const f2AtMid = gaussian(xMid, 1, sigma2, amplitude2);
            
            if (f1AtMid > f2AtMid) {
                // f1 (blue) is stronger at this point - classify as signal -1
                f1CorrectArea += f1SegmentArea;  // Blue signal correctly classified
                redFlipArea += f2SegmentArea;    // Red signal misclassified as blue
            } else {
                // f2 (red) is stronger at this point - classify as signal 1  
                blueFlipArea += f1SegmentArea;   // Blue signal misclassified as red
                f2CorrectArea += f2SegmentArea;  // Red signal correctly classified
            }
        }
    }
    
    // Calculate approximate decision boundary for display (where signals are equal)
    let decisionBoundary = 0;
    if (intersections.length > 0) {
        // Use the intersection closest to center for display
        decisionBoundary = intersections.reduce((closest, current) => 
            Math.abs(current) < Math.abs(closest) ? current : closest
        );
    }
    
    return {
        blueFlipArea,
        redFlipArea,
        totalBitflip: blueFlipArea + redFlipArea,
        f1ErasureArea,
        f2ErasureArea,
        totalErasure: f1ErasureArea + f2ErasureArea,
        f1CorrectArea,
        f2CorrectArea,
        totalCorrect: f1CorrectArea + f2CorrectArea,
        intersections,
        decisionBoundary,  // For display purposes only
        integrationWindow: window
    };
}


function findIntersectionsAlgebraicImproved(sigma1, sigma2, amplitude1, amplitude2) {
    const A1 = amplitude1, A2 = amplitude2;
    const s1 = sigma1, s2 = sigma2;
    
    // Handle identical curves
    if (Math.abs(s1 - s2) < 1e-12 && Math.abs(A1 - A2) < 1e-12) {
        return [0]; // Identical curves intersect at midpoint
    }
    
    // For very similar sigmas, use different approach
    if (Math.abs(s1 - s2) < 1e-6) {
        if (Math.abs(A1 - A2) < 1e-12) {
            return [0]; // Same amplitude, intersection at midpoint
        }
        // Different amplitudes, same sigma - intersection where amplitudes balance
        const intersection = Math.log(A2/A1) * s1 * s1 / 2;
        return [intersection];
    }
    
    const inv_s1_sq = 1 / (s1 * s1);
    const inv_s2_sq = 1 / (s2 * s2);
    
    // Corrected coefficients for intersection equation
    const a = 0.5 * (inv_s2_sq - inv_s1_sq);
    const b = -(inv_s2_sq + inv_s1_sq);
    const c = Math.log(A2 / s2) - Math.log(A1 / s1) - 0.5 * (inv_s2_sq - inv_s1_sq);
    
    // Handle linear case
    if (Math.abs(a) < 1e-12) {
        if (Math.abs(b) < 1e-12) {
            return []; // No intersection
        }
        return [-c / b];
    }
    
    // Quadratic case
    const discriminant = b * b - 4 * a * c;
    
    if (discriminant < 0) {
        return [];
    }
    
    if (discriminant < 1e-12) {
        return [-b / (2 * a)];
    }
    
    const sqrt_d = Math.sqrt(discriminant);
    const x1 = (-b + sqrt_d) / (2 * a);
    const x2 = (-b - sqrt_d) / (2 * a);
    
    return [x1, x2].sort((a, b) => a - b);
}

function getDecisionBoundaryImproved(intersections, sigma1, sigma2, amplitude1, amplitude2) {
    if (intersections.length === 0) {
        // No intersections - use amplitude-weighted midpoint
        const totalAmp = amplitude1 + amplitude2;
        if (totalAmp === 0) return 0;
        
        // Weight toward the stronger signal
        return (-1 * amplitude1 + 1 * amplitude2) / totalAmp;
    }
    
    if (intersections.length === 1) {
        return intersections[0];
    }
    
    // Multiple intersections: choose based on which gives most balanced classification
    let bestBoundary = intersections[0];
    let bestBalance = Infinity;
    
    for (const boundary of intersections) {
        // Calculate how balanced this boundary makes the classification
        const leftWeight = amplitude1 * (1 + boundary); // How much signal 1 is left of boundary
        const rightWeight = amplitude2 * (1 - boundary); // How much signal 2 is right of boundary
        const imbalance = Math.abs(leftWeight - rightWeight);
        
        if (imbalance < bestBalance) {
            bestBalance = imbalance;
            bestBoundary = boundary;
        }
    }
    
    return bestBoundary;
}

function calculateCorrectOverlapImproved(sigma1, sigma2, amplitude1, amplitude2, threshold) {
    // Use dynamic window that adapts to signal width
    const window = calculateDynamicWindow(sigma1, sigma2, amplitude1, amplitude2);
    
    // Use finer step size for more accurate integration
    const step = Math.min(0.001, Math.min(sigma1, sigma2) / 100);
    
    // Generate extended value arrays
    const xValues = [];
    const f1Values = [];
    const f2Values = [];
    
    for (let x = window.xStart; x <= window.xEnd; x += step) {
        xValues.push(x);
        f1Values.push(gaussian(x, -1, sigma1, amplitude1));
        f2Values.push(gaussian(x, 1, sigma2, amplitude2));
    }
    
    // Find intersections with improved algorithm
    const intersections = findIntersectionsAlgebraicImproved(sigma1, sigma2, amplitude1, amplitude2);
    const decisionBoundary = getDecisionBoundaryImproved(intersections, sigma1, sigma2, amplitude1, amplitude2);
    
    // Initialize accumulators
    let blueFlipArea = 0;
    let redFlipArea = 0;
    let f1ErasureArea = 0;
    let f2ErasureArea = 0;
    let f1CorrectArea = 0;
    let f2CorrectArea = 0;
    
    // Integrate using trapezoidal rule
    for (let i = 0; i < xValues.length - 1; i++) {
        const x = xValues[i];
        const xNext = xValues[i + 1];
        const dx = xNext - x;
        const xMid = (x + xNext) / 2;
        
        // Get function values and compute segment areas
        const f1Avg = (f1Values[i] + f1Values[i + 1]) / 2;
        const f2Avg = (f2Values[i] + f2Values[i + 1]) / 2;
        
        const f1SegmentArea = f1Avg * dx;
        const f2SegmentArea = f2Avg * dx;
        
        // Check if in erasure region
        const inErasure = isErased(xMid, threshold);
        
        if (inErasure) {
            f1ErasureArea += f1SegmentArea;
            f2ErasureArea += f2SegmentArea;
        } else {
            // Classify based on decision boundary
            if (xMid > decisionBoundary) {
                // Right side - should be classified as +1 (red)
                blueFlipArea += f1SegmentArea;   // Blue signal misclassified
                f2CorrectArea += f2SegmentArea;  // Red signal correct
            } else {
                // Left side - should be classified as -1 (blue)
                f1CorrectArea += f1SegmentArea;  // Blue signal correct
                redFlipArea += f2SegmentArea;    // Red signal misclassified
            }
        }
    }
    
    return {
        blueFlipArea,
        redFlipArea,
        totalBitflip: blueFlipArea + redFlipArea,
        f1ErasureArea,
        f2ErasureArea,
        totalErasure: f1ErasureArea + f2ErasureArea,
        f1CorrectArea,
        f2CorrectArea,
        totalCorrect: f1CorrectArea + f2CorrectArea,
        intersections,
        decisionBoundary,
        integrationWindow: window
    };
}

function calculateBaselineErrorProbability(sigma1, sigma2, amplitude1, amplitude2) {
    // Use current display window for consistency
    const window = {
        xStart: xStart,
        xEnd: xEnd
    };
    
    // USE IMPROVED CALCULATION with consistent window
    const overlapResult = calculateCorrectOverlapImprovedWithWindow(
        sigma1, sigma2, amplitude1, amplitude2, 0, window
    );
    
    // Calculate total masses using the same window and method
    const step = Math.min(0.001, Math.min(sigma1, sigma2) / 100);
    let totalF1Mass = 0, totalF2Mass = 0;
    
    for (let x = window.xStart; x <= window.xEnd; x += step) {
        const f1 = gaussian(x, -1, sigma1, amplitude1);
        const f2 = gaussian(x, 1, sigma2, amplitude2);
        totalF1Mass += f1 * step;
        totalF2Mass += f2 * step;
    }
    const totalMass = totalF1Mass + totalF2Mass;
    
    return totalMass > 0 ? overlapResult.totalBitflip / totalMass : 0;
}

// Helper function to convert a hex color string to an RGB object
function hexToRgb(hex) {
  // Remove '#' if present
  hex = hex.replace(/^#/, '');
  // Expand shorthand form (e.g. "03F") to full form ("0033FF")
  if (hex.length === 3) {
    hex = hex.split('').map(c => c + c).join('');
  }
  const bigint = parseInt(hex, 16);
  return {
    r: (bigint >> 16) & 255,
    g: (bigint >> 8) & 255,
    b: bigint & 255
  };
}

function generateCapacityVsErrorCurve(sigma1, sigma2, amplitude1, amplitude2, currentXStart, currentXEnd) {
    const N = 50;
    const maxThreshold = 20;
    let maxErrorProb = 0;
    let maxCapacityInData = 0;
    
    let minCapacity = Infinity;
    let maxCapacity = -Infinity;
    let minCapacityPoint = null;
    let maxCapacityPoint = null;
    
    // FIXED: Use the SAME window as the operating point calculation
    const window = {
        xStart: xStart,  // Use current display window, not passed parameters
        xEnd: xEnd       // Use current display window, not passed parameters
    };
    
    // Generate curve for ALL threshold values, independent of current setting
    const thresholds = [];
    for (let i = 0; i <= N; i++) {
        thresholds.push((i / N) * maxThreshold);
    }
    
    const rawPoints = [];
    
    // Calculate for each threshold using SAME method as operating point
    for (const testThreshold of thresholds) {
        const result = calculateCapacityAtThreshold(sigma1, sigma2, amplitude1, amplitude2, testThreshold, window);
        maxErrorProb = Math.max(maxErrorProb, result.errorProbability);
        maxCapacityInData = Math.max(maxCapacityInData, result.capacity);

        rawPoints.push({
            errorProbability: result.errorProbability,
            capacity: result.capacity,
            threshold: testThreshold
        });
        
        // Track min/max for raw data
        if (result.capacity < minCapacity) {
            minCapacity = result.capacity;
            minCapacityPoint = {
                errorProbability: result.errorProbability,
                capacity: result.capacity,
                threshold: testThreshold
            };
        }
        if (result.capacity > maxCapacity) {
            maxCapacity = result.capacity;
            maxCapacityPoint = {
                errorProbability: result.errorProbability,
                capacity: result.capacity,
                threshold: testThreshold
            };
        }
    }
    
    // Update global max values
    capacityVsErrorXMax = maxErrorProb;
    capacityVsErrorYMax = maxCapacityInData;
    
    const pts = [];
    
    // Convert to SVG coordinates
    rawPoints.forEach(point => {
        pts.push({
            x: 50 + (point.errorProbability / maxErrorProb) * 200,
            y: 170 - (point.capacity / maxCapacityInData) * 120,
            threshold: point.threshold,
            capacity: point.capacity,
            errorProbability: point.errorProbability
        });
    });
    
    // Scale min/max points for SVG coordinates
    capacityVsErrorMinPoint = {
        x: 50 + (minCapacityPoint.errorProbability / maxErrorProb) * 200,
        y: 170 - (minCapacityPoint.capacity / maxCapacityInData) * 120,
        capacity: minCapacityPoint.capacity,
        errorProbability: minCapacityPoint.errorProbability,
        threshold: minCapacityPoint.threshold
    };
    
    capacityVsErrorMaxPoint = {
        x: 50 + (maxCapacityPoint.errorProbability / maxErrorProb) * 200,
        y: 170 - (maxCapacityPoint.capacity / maxCapacityInData) * 120,
        capacity: maxCapacityPoint.capacity,
        errorProbability: maxCapacityPoint.errorProbability,
        threshold: maxCapacityPoint.threshold
    };

    return pts;
}

function createDynamicCapacityGradient(blueRatio, redRatio) {
  // Check if we can use cached gradient
  const currentInputs = `${blueRatio.toFixed(4)}_${redRatio.toFixed(4)}`;
  if (lastGradientInputs === currentInputs && cachedGradient) {
    return cachedGradient;
  }
  
  // Handle edge cases
  if (blueRatio + redRatio === 0) {
    cachedGradient = {
      stop1: '#4158D0',
      stop2: '#C850C0', 
      stop3: '#8B4CB8'
    };
    lastGradientInputs = currentInputs;
    return cachedGradient;
  }
  
  // Normalize the ratios
  const total = blueRatio + redRatio;
  const normalizedBlue = blueRatio / total;
  const normalizedRed = redRatio / total;
  
  // Define base colors
  const blueGradient = {
    stop1: '#4d6afb',
    stop2: '#00f7ff', 
    stop3: '#4d6afb'
  };
  
  const redGradient = {
    stop1: '#fb4d4d',
    stop2: '#ff4000',
    stop3: '#eb0000'
  };
  
  const purpleGradient = {
    stop1: '#8B4CB8',
    stop2: '#8B4CB8',
    stop3: '#8B4CB8'
  };
  
  // Fast interpolation function
  function interpolateHex(color1, color2, t) {
    const hex1 = color1.replace('#', '');
    const hex2 = color2.replace('#', '');
    
    const r1 = parseInt(hex1.substr(0, 2), 16);
    const g1 = parseInt(hex1.substr(2, 2), 16);
    const b1 = parseInt(hex1.substr(4, 2), 16);
    
    const r2 = parseInt(hex2.substr(0, 2), 16);
    const g2 = parseInt(hex2.substr(2, 2), 16);
    const b2 = parseInt(hex2.substr(4, 2), 16);
    
    const r = Math.round(r1 + (r2 - r1) * t);
    const g = Math.round(g1 + (g2 - g1) * t);
    const b = Math.round(b1 + (b2 - b1) * t);
    
    return `#${r.toString(16).padStart(2, '0')}${g.toString(16).padStart(2, '0')}${b.toString(16).padStart(2, '0')}`;
  }
  
  if (normalizedBlue > normalizedRed) {
    const dominance = (normalizedBlue - 0.5) / 0.5;
    cachedGradient = {
      stop1: interpolateHex(purpleGradient.stop1, blueGradient.stop1, dominance),
      stop2: interpolateHex(purpleGradient.stop2, blueGradient.stop2, dominance),
      stop3: interpolateHex(purpleGradient.stop3, blueGradient.stop3, dominance)
    };
  } else if (normalizedRed > normalizedBlue) {
    const dominance = (normalizedRed - 0.5) / 0.5;
    cachedGradient = {
      stop1: interpolateHex(purpleGradient.stop1, redGradient.stop1, dominance),
      stop2: interpolateHex(purpleGradient.stop2, redGradient.stop2, dominance),
      stop3: interpolateHex(purpleGradient.stop3, redGradient.stop3, dominance)
    };
  } else {
    cachedGradient = purpleGradient;
  }
  
  lastGradientInputs = currentInputs;
  return cachedGradient;
}

function binaryEntropy(p) {
  if (p === 0 || p === 1) return 0;
  return -p * Math.log2(p) - (1 - p) * Math.log2(1 - p);
}

function erf(x) {
  const a1=0.254829592,a2=-0.284496736,a3=1.421413741,a4=-1.453152027,a5=1.061405429,p=0.3275911;
  const sign = x < 0 ? -1 : 1; x = Math.abs(x);
  const t = 1/(1+p*x);
  const y = 1 - (((((a5*t + a4)*t) + a3)*t + a2)*t + a1)*t*Math.exp(-x*x);
  return sign*y;
}
function Phi(z){ return 0.5*(1+erf(z/Math.SQRT2)); }

// ===================== BERNOULLI-GAUSSIAN (BG) FALLBACK FUNCTIONS =====================
// These are JS fallbacks for the Rust WASM BG functions

// Normalized Gaussian PDF
function pdfNorm(x, mu, sigma) {
  const coeff = 1 / (Math.sqrt(2 * Math.PI) * sigma);
  const expo = -((x - mu) * (x - mu)) / (2 * sigma * sigma);
  return coeff * Math.exp(expo);
}

// Bernoulli–Gaussian PDF (variance mixture), amplitude = prior/weight
export function pdfBG(x, mu, sigma0, sigma1, q, amplitude = 1) {
  const qq = Math.min(1, Math.max(0, q));
  const base = (1 - qq) * pdfNorm(x, mu, sigma0) + qq * pdfNorm(x, mu, sigma1);
  return amplitude * base;
}

// Erasure check identical to Rust logic
function isErasedJS(x, threshold) {
  if (threshold === 0) return false;
  if (threshold > 0) return x >= -threshold && x <= threshold;
  return x <= threshold;
}

// Integrate BG overlap with trapezoids (mirrors Rust)
export function calculateOverlapBGImprovedJS(
  sigma0_1, sigma1_1, q1, amplitude1,
  sigma0_2, sigma1_2, q2, amplitude2,
  threshold, x_start, x_end
) {
  const minSigma = Math.min(sigma0_1, sigma1_1, sigma0_2, sigma1_2);
  const step = Math.min(minSigma / 100, 0.001);

  let blue_flip_area = 0;
  let red_flip_area = 0;
  let f1_erasure_area = 0;
  let f2_erasure_area = 0;
  let f1_correct_area = 0;
  let f2_correct_area = 0;
  let total_f1_mass = 0;
  let total_f2_mass = 0;

  for (let x = x_start; x <= x_end; x += step) {
    const x_next = x + step;
    const dx = step;
    const x_mid = 0.5 * (x + x_next);

    const f1_curr = pdfBG(x,      -1, sigma0_1, sigma1_1, q1, amplitude1);
    const f1_next = pdfBG(x_next, -1, sigma0_1, sigma1_1, q1, amplitude1);
    const f2_curr = pdfBG(x,      +1, sigma0_2, sigma1_2, q2, amplitude2);
    const f2_next = pdfBG(x_next, +1, sigma0_2, sigma1_2, q2, amplitude2);

    const f1_avg = 0.5 * (f1_curr + f1_next);
    const f2_avg = 0.5 * (f2_curr + f2_next);
    const f1_seg = f1_avg * dx;
    const f2_seg = f2_avg * dx;

    total_f1_mass += f1_seg;
    total_f2_mass += f2_seg;

    const in_erasure = isErasedJS(x_mid, threshold);
    if (in_erasure) {
      f1_erasure_area += f1_seg;
      f2_erasure_area += f2_seg;
    } else {
      const f1_mid = pdfBG(x_mid, -1, sigma0_1, sigma1_1, q1, amplitude1);
      const f2_mid = pdfBG(x_mid, +1, sigma0_2, sigma1_2, q2, amplitude2);
      if (f1_mid > f2_mid) {
        // decide -1
        f1_correct_area += f1_seg;
        red_flip_area += f2_seg;
      } else {
        // decide +1
        blue_flip_area += f1_seg;
        f2_correct_area += f2_seg;
      }
    }
  }

  const total_mass = total_f1_mass + total_f2_mass;
  return {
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
    total_mass
  };
}

// Capacity at τ for BG (JS)
export function calculateCapacityAtThresholdBG_JS(
  sigma0_1, sigma1_1, q1, amplitude1,
  sigma0_2, sigma1_2, q2, amplitude2,
  threshold, x_start, x_end
) {
  const r = calculateOverlapBGImprovedJS(
    sigma0_1, sigma1_1, q1, amplitude1,
    sigma0_2, sigma1_2, q2, amplitude2,
    threshold, x_start, x_end
  );
  if (r.total_mass === 0) return 0;
  const p_erase = r.total_erasure / r.total_mass;
  const live = r.total_mass - r.total_erasure;
  const p_cond = live > 0 ? r.total_bitflip / live : 0;
  return (1 - binaryEntropy(p_cond)) * (1 - p_erase);
}

// Curve vs τ for BG (JS)
export function generateCapacityCurveBatchBG_JS(
  sigma0_1, sigma1_1, q1, amplitude1,
  sigma0_2, sigma1_2, q2, amplitude2,
  x_start, x_end, num_points, max_threshold
) {
  const out = []; // [tau, P_erase, C, ...]
  for (let i = 0; i <= num_points; i++) {
    const tau = (i / num_points) * max_threshold;
    const r = calculateOverlapBGImprovedJS(
      sigma0_1, sigma1_1, q1, amplitude1,
      sigma0_2, sigma1_2, q2, amplitude2,
      tau, x_start, x_end
    );
    const total = r.total_mass;
    const p_erase = total > 0 ? r.total_erasure / total : 0;
    const live = total - r.total_erasure;
    const p_cond = live > 0 ? r.total_bitflip / live : 0;
    const cap = (1 - binaryEntropy(p_cond)) * (1 - p_erase);
    out.push(tau, p_erase, cap);
  }
  return out;
}

// Optional: AWGN-like benchmark line for BG (variance mixture)
export function calculateSNRCapacityBG_JS(
  sigma0_1, sigma1_1, q1,
  sigma0_2, sigma1_2, q2
) {
  const var1 = (1 - q1) * sigma0_1 * sigma0_1 + q1 * sigma1_1 * sigma1_1;
  const var2 = (1 - q2) * sigma0_2 * sigma0_2 + q2 * sigma1_2 * sigma1_2;
  const effVar = 0.5 * (var1 + var2);
  const snr = effVar > 0 ? 1 / effVar : Infinity;
  return 0.5 * Math.log2(1 + snr);
}

// ===================== END BG FALLBACK FUNCTIONS =====================

// Helper to convert old (sigma, q, k) parameters to BG (sigma0, sigma1, q) parameters
function convertToBGParams(sigma, q, k) {
  return {
    sigma0: sigma,           // quiet/small variance
    sigma1: k * sigma,       // impulsive/large variance (k times larger)
    q: q                     // impulse probability (unchanged)
  };
}

// Wrapper to call BG functions with old parameter signature
function calculateCapacityBG_Wrapper(sigma, tau, q, k, x_start, x_end) {
  const bg = convertToBGParams(sigma, q, k);
  try {
    // Try WASM first
    return wasmCalculateCapacityBG(
      bg.sigma0, bg.sigma1, bg.q, 1.0,  // class -1
      bg.sigma0, bg.sigma1, bg.q, 1.0,  // class +1
      tau, x_start, x_end
    );
  } catch (e) {
    // Fall back to JS
    return calculateCapacityAtThresholdBG_JS(
      bg.sigma0, bg.sigma1, bg.q, 1.0,
      bg.sigma0, bg.sigma1, bg.q, 1.0,
      tau, x_start, x_end
    );
  }
}

// === Mixture terms for NO-UPPER policy at threshold τ, impulse ±A ===
// We average over s = ±1 and A = ±A (equiprobable).
function p_impulse_no_upper(tau, sigma, A){
  // For s=+1: X ~ N(1+A, σ^2), error if X < -tau
  const e1 = Phi((-tau - (1 + A)) / sigma);
  // For s=-1: X ~ N(-1 + A, σ^2), error if X > tau
  const e2 = 1 - Phi((tau - (-1 + A)) / sigma); // = 1 - Phi((tau+1 - A)/σ)
  // Average over s, then average again over A=±A (done by caller)
  return 0.5*(e1 + e2);
}

function epsL_impulse_no_upper(tau, sigma, A){
  // Lower erasure: |X| <= tau
  // s=+1: X ~ N(1+A, σ^2)
  const l1 = Phi((tau - (1 + A))/sigma) - Phi((-tau - (1 + A))/sigma);
  // s=-1: X ~ N(-1 + A, σ^2)
  const l2 = Phi((tau - (-1 + A))/sigma) - Phi((-tau - (-1 + A))/sigma);
  return 0.5*(l1 + l2);
}

// Average over A = ±kσ (discrete symmetric impulses)
function p_impulse_no_upper_avg(tau, sigma, k){
  const A = k * sigma;
  return 0.5 * p_impulse_no_upper(tau, sigma, +A) + 0.5 * p_impulse_no_upper(tau, sigma, -A);
}

function epsL_impulse_no_upper_avg(tau, sigma, k){
  const A = k * sigma;
  return 0.5 * epsL_impulse_no_upper(tau, sigma, +A) + 0.5 * epsL_impulse_no_upper(tau, sigma, -A);
}


function generateCatmullRomPath(points) {
  if (points.length < 2) return '';
  if (points.length === 2) {
    return `M ${points[0].x} ${points[0].y} L ${points[1].x} ${points[1].y}`;
  }
  
  // Use fewer control points for better performance
  const decimationFactor = Math.max(1, Math.floor(points.length / 25)); // Max 25 points
  const decimatedPoints = points.filter((_, index) => index % decimationFactor === 0);
  
  // Always include the last point
  if (decimatedPoints[decimatedPoints.length - 1] !== points[points.length - 1]) {
    decimatedPoints.push(points[points.length - 1]);
  }
  
  let path = `M ${decimatedPoints[0].x} ${decimatedPoints[0].y}`;
  
  for (let i = 0; i < decimatedPoints.length - 1; i++) {
    const p0 = decimatedPoints[Math.max(0, i - 1)];
    const p1 = decimatedPoints[i];
    const p2 = decimatedPoints[i + 1];
    const p3 = decimatedPoints[Math.min(decimatedPoints.length - 1, i + 2)];
    
    // Simplified Catmull-Rom to Bézier conversion
    const cp1x = p1.x + (p2.x - p0.x) / 6;
    const cp1y = p1.y + (p2.y - p0.y) / 6;
    const cp2x = p2.x - (p3.x - p1.x) / 6;
    const cp2y = p2.y - (p3.y - p1.y) / 6;
    
    path += ` C ${cp1x} ${cp1y} ${cp2x} ${cp2y} ${p2.x} ${p2.y}`;
  }
  
  return path;
}

let cachedGradient = null;
let lastGradientInputs = null;


function plotChannelCapacityGraph() {
  const epsilonValues = [];
  const capacityValues = [];
  const step = 0.001;

  for (let eps = 0; eps <= 1; eps += step) {
    epsilonValues.push(eps);
    const H = binaryEntropy(errorProbability);
    const capacity = (1 - H) * (1 - eps);
    capacityValues.push(capacity);
  }

  const trace = {
    x: epsilonValues,
    y: capacityValues,
    mode: 'lines',
    name: 'Channel Capacity (BSEC)',
    line: { color: '#FF8C00', width: 2.5 }
  };

  const layout = {
    title: 'Channel Capacity vs Erasure (ε)',
    xaxis: {
      title: 'Erasure Probability (ε)',
      range: [0, 1]
    },
    yaxis: {
      title: 'Capacity (bits per symbol)',
      range: [0, 1]
    },
    paper_bgcolor: 'rgba(255,255,255,0.05)',
    plot_bgcolor: 'rgba(255,255,255,0.02)',
    font: {
      color: 'white'
    }
  };

  const config = {
    responsive: true
  };

  const capacityDiv = document.getElementById('capacity-plot');
  if (capacityDiv) {
    Plotly.newPlot(capacityDiv, [trace], layout, config);
  }
}

function generateCapacityCurve(sigma1, sigma2, amplitude1, amplitude2, currentXStart, currentXEnd) {
    if (wasmReady) {
        console.log('🚀 Using WASM for capacity curve generation - AXIS SCALING FIXED');
        const N = 50;
        const maxThreshold = 20;
        
        const window = {
            xStart: xStart,
            xEnd: xEnd
        };
        
        const thresholds = [];
        for (let i = 0; i <= N; i++) {
            thresholds.push((i / N) * maxThreshold);
        }
        
        const rawPoints = [];
        let minCapacity = Infinity;
        let maxCapacity = -Infinity;
        let minCapacityPoint = null;
        let maxCapacityPoint = null;
        let maxErasureProbability = 0;
        
        // First pass: collect raw data and find ranges
        for (const testThreshold of thresholds) {
            const result = calculateCapacityAtThreshold(sigma1, sigma2, amplitude1, amplitude2, testThreshold, window);
            
            rawPoints.push({
                erasureProbability: result.erasureProbability,
                capacity: result.capacity,
                threshold: testThreshold
            });
            
            maxErasureProbability = Math.max(maxErasureProbability, result.erasureProbability);
            
            if (result.capacity < minCapacity) {
                minCapacity = result.capacity;
                minCapacityPoint = {
                    erasureProbability: result.erasureProbability,
                    capacity: result.capacity,
                    threshold: testThreshold
                };
            }
            if (result.capacity > maxCapacity) {
                maxCapacity = result.capacity;
                maxCapacityPoint = {
                    erasureProbability: result.erasureProbability,
                    capacity: result.capacity,
                    threshold: testThreshold
                };
            }
        }
        
        // FIXED: Store the actual ranges globally for axis labels
        capacityCurveErasureXMax = maxErasureProbability;
        capacityCurveCapacityYMax = 1;
        
        // Second pass: convert to SVG coordinates using NORMALIZED scaling
        const pts = [];
        for (const point of rawPoints) {
            pts.push({
                x: 50 + (point.erasureProbability / maxErasureProbability) * 200,
                y: 170 - (point.capacity / maxCapacity) * 120,
                threshold: point.threshold,
                capacity: point.capacity,
                erasureProbability: point.erasureProbability
            });
        }
        
        // Store min/max points with normalized coordinates
        capacityCurveMinPoint = {
            x: 50 + (minCapacityPoint.erasureProbability / maxErasureProbability) * 200,
            y: 170 - (minCapacityPoint.capacity / maxCapacity) * 120,
            capacity: minCapacityPoint.capacity,
            erasureProbability: minCapacityPoint.erasureProbability,
            threshold: minCapacityPoint.threshold
        };
        
        capacityCurveMaxPoint = {
            x: 50 + (maxCapacityPoint.erasureProbability / maxErasureProbability) * 200,
            y: 170 - (maxCapacityPoint.capacity / maxCapacity) * 120,
            capacity: maxCapacityPoint.capacity,
            erasureProbability: maxCapacityPoint.erasureProbability,
            threshold: maxCapacityPoint.threshold
        };
        
        // Store the scaling factors globally for operating point consistency
        window.capacityCurveXMax = 1.0;
        window.capacityCurveYMax = maxCapacity;
        
        return pts;
    } else {
        return generateCapacityCurve_JS(sigma1, sigma2, amplitude1, amplitude2, currentXStart, currentXEnd);
    }
}


function generateCapacityCurve_Fixed01(sigma1, sigma2, amplitude1, amplitude2, currentXStart, currentXEnd) {
      const N = 50;
      const maxThreshold = 20;
       
      const window = {
            xStart: xStart,
            xEnd: xEnd
      };
       
      const thresholds = [];
      for (let i = 0; i <= N; i++) {
            thresholds.push((i / N) * maxThreshold);
      }
       
      const rawPoints = [];
      let minCapacity = Infinity;
      let maxCapacity = -Infinity;
      let minCapacityPoint = null;
      let maxCapacityPoint = null;
       
      // First pass: collect raw data and find capacity range
      for (const testThreshold of thresholds) {
            const result = calculateCapacityAtThreshold(sigma1, sigma2, amplitude1, amplitude2, testThreshold, window);
             
            rawPoints.push({
                  erasureProbability: result.erasureProbability,
                  capacity: result.capacity,
                  threshold: testThreshold
            });
             
            if (result.capacity < minCapacity) {
                  minCapacity = result.capacity;
                  minCapacityPoint = {
                        erasureProbability: result.erasureProbability,
                        capacity: result.capacity,
                        threshold: testThreshold
                  };
            }
            if (result.capacity > maxCapacity) {
                  maxCapacity = result.capacity;
                  maxCapacityPoint = {
                        erasureProbability: result.erasureProbability,
                        capacity: result.capacity,
                        threshold: testThreshold
                  };
            }
      }
       
    // Ensure maxCapacity is not zero to prevent division errors
    const yAxisMax = maxCapacity > 0 ? maxCapacity : 1;

      // Second pass: convert to SVG coordinates using proper scaling for capacity
      const pts = [];
      for (const point of rawPoints) {
            pts.push({
                  x: 50 + point.erasureProbability * 200,   // Direct 0-1 scaling for erasure
                  y: 170 - (point.capacity / yAxisMax) * 120,   // FIXED: Scale by actual max capacity
                  threshold: point.threshold,
                  capacity: point.capacity,
                  erasureProbability: point.erasureProbability
            });
      }
       
      // Store min/max points with same corrected scaling
      capacityCurveMinPoint = {
            x: 50 + minCapacityPoint.erasureProbability * 200,
            y: 170 - (minCapacityPoint.capacity / yAxisMax) * 120, // FIXED
            capacity: minCapacityPoint.capacity,
            erasureProbability: minCapacityPoint.erasureProbability,
            threshold: minCapacityPoint.threshold
      };
       
      capacityCurveMaxPoint = {
            x: 50 + maxCapacityPoint.erasureProbability * 200,
            y: 170 - (maxCapacityPoint.capacity / yAxisMax) * 120, // FIXED
            capacity: maxCapacityPoint.capacity,
            erasureProbability: maxCapacityPoint.erasureProbability,
            threshold: maxCapacityPoint.threshold
      };
       
      // Store scaling factors for operating point consistency
      window.capacityCurveXMax = 1.0;
      window.capacityCurveYMax = yAxisMax;
       
      return pts;
}

// Update the JS version too
function generateCapacityCurve_JS(sigma1, sigma2, amplitude1, amplitude2, currentXStart, currentXEnd) {
    const N = 30;
    const maxThreshold = 20;
    
    let minCapacity = Infinity;
    let maxCapacity = -Infinity;
    let minCapacityPoint = null;
    let maxCapacityPoint = null;
    let maxErasureProbability = 0;
    
    const window = {
        xStart: xStart,
        xEnd: xEnd
    };
    
    const thresholds = [];
    for (let i = 0; i <= N; i++) {
        thresholds.push((i / N) * maxThreshold);
    }
    
    const rawPoints = [];
    
    // First pass: collect data and find ranges
    for (const testThreshold of thresholds) {
        const result = calculateCapacityAtThreshold(sigma1, sigma2, amplitude1, amplitude2, testThreshold, window);
        
        rawPoints.push({
            erasureProbability: result.erasureProbability,
            capacity: result.capacity,
            threshold: testThreshold
        });
        
        maxErasureProbability = Math.max(maxErasureProbability, result.erasureProbability);
        
        if (result.capacity < minCapacity) {
            minCapacity = result.capacity;
            minCapacityPoint = {
                erasureProbability: result.erasureProbability,
                capacity: result.capacity,
                threshold: testThreshold
            };
        }
        if (result.capacity > maxCapacity) {
            maxCapacity = result.capacity;
            maxCapacityPoint = {
                erasureProbability: result.erasureProbability,
                capacity: result.capacity,
                threshold: testThreshold
            };
        }
    }
    
    // FIXED: Store the actual ranges globally for axis labels
    capacityCurveErasureXMax = 1;
    capacityCurveCapacityYMax = 1;
    
    // Second pass: convert to SVG coordinates with normalized scaling
    const pts = [];
    for (const point of rawPoints) {
        pts.push({
            x: 50 + (point.erasureProbability / maxErasureProbability) * 200,
            y: 170 - (point.capacity / maxCapacity) * 120,
            threshold: point.threshold,
            capacity: point.capacity,
            erasureProbability: point.erasureProbability
        });
    }
    
    // Store min/max points with normalized coordinates
    capacityCurveMinPoint = {
        x: 50 + (minCapacityPoint.erasureProbability / maxErasureProbability) * 200,
        y: 170 - (minCapacityPoint.capacity / maxCapacity) * 120,
        capacity: minCapacityPoint.capacity,
        erasureProbability: minCapacityPoint.erasureProbability,
        threshold: minCapacityPoint.threshold
    };
    
    capacityCurveMaxPoint = {
        x: 50 + (maxCapacityPoint.erasureProbability / maxErasureProbability) * 200,
        y: 170 - (maxCapacityPoint.capacity / maxCapacity) * 120,
        capacity: maxCapacityPoint.capacity,
        erasureProbability: maxCapacityPoint.erasureProbability,
        threshold: maxCapacityPoint.threshold
    };
    
    // Store for operating point consistency
    window.capacityCurveXMax = maxErasureProbability;
    window.capacityCurveYMax = maxCapacity;
    
    return pts;
}

function validateQ(event) {
    const inputValue = parseFloat(event.target.value);
    
    // Allow empty input while typing
    if (event.target.value === '' || isNaN(inputValue)) {
        return;
    }
    
    const oldValue = q;
    const newValue = Math.min(1, Math.max(0, inputValue));
    
    if (!isNaN(newValue)) {
        q = newValue;
        if (showImpulsiveCapacityGraph && mode === 'impulsive') {
            debouncedImpulsiveCapacityUpdate();
        }
    }
}

function handleQSliderWheel(event) {
    event.preventDefault();
    
    // Determine direction from wheel event
    const delta = event.deltaX || event.deltaY;
    const direction = delta > 0 ? -1 : 1; // -1 to decrease, 1 to increase
    
    const adjustmentAmount = 0.01; // 1% increments
    
    q = Math.min(1, Math.max(0, q + direction * adjustmentAmount));
    q = Math.round(q * 100) / 100; // Round to 2 decimal places
    
    if (showImpulsiveCapacityGraph && mode === 'impulsive') {
        debouncedImpulsiveCapacityUpdate();
    }
}

function validateImpulsiveK(event) {
    const inputValue = parseFloat(event.target.value);
    
    if (event.target.value === '' || isNaN(inputValue)) {
        return;
    }
    
    const oldValue = impulsiveK;
    const newValue = Math.min(10, Math.max(0.5, inputValue));
    
    if (!isNaN(newValue)) {
        impulsiveK = newValue;
        if (showImpulsiveCapacityGraph && mode === 'impulsive') {
            debouncedImpulsiveCapacityUpdate();
        }
    }
}

function handleImpulsiveKSliderWheel(event) {
    event.preventDefault();
    
    const delta = event.deltaX || event.deltaY;
    const direction = delta > 0 ? -1 : 1;
    
    const adjustmentAmount = 0.1;
    
    impulsiveK = Math.min(10, Math.max(0.5, impulsiveK + direction * adjustmentAmount));
    impulsiveK = Math.round(impulsiveK * 10) / 10;
    
    if (showImpulsiveCapacityGraph && mode === 'impulsive') {
        debouncedImpulsiveCapacityUpdate();
    }
}


function showTooltip(event, text) {
  tooltipVisible = true;
  tooltipText = text;
  tooltipX = event.clientX - 260;
  tooltipY = event.clientY;
}

function hideTooltip() {
  tooltipVisible = false;
}

// Helper function to interpolate between two hex colors given a factor t (0 <= t <= 1)
function interpolateColor(color1, color2, t) {
  const c1 = hexToRgb(color1);
  const c2 = hexToRgb(color2);
  const r = Math.round(c1.r + (c2.r - c1.r) * t);
  const g = Math.round(c1.g + (c2.g - c1.g) * t);
  const b = Math.round(c1.b + (c2.b - c1.b) * t);
  return `rgb(${r}, ${g}, ${b})`;
}

// Main function to calculate the line color based on probability (0 <= prob <= 1)
function calculateLineColor(prob) {
  // Clamp the probability to [0, 1] if necessary
  prob = Math.min(1, Math.max(0, prob));

  if (prob <= 0.5) {
    // For probabilities between 0 and 0.5, interpolate between #4158D0 and #C850C0
    let t = prob / 0.5; // Normalizes the value so that 0->0 and 0.5->1
    return interpolateColor("#4158D0", "#C850C0", t);
  } else {
    // For probabilities between 0.5 and 1, interpolate between #C850C0 and #FFCC70
    let t = (prob - 0.5) / 0.5; // Normalizes the value so that 0.5->0 and 1->1
    return interpolateColor("#C850C0", "#ffcc00", t);
  }
}

function getLineStyle(prob) {
  const color = calculateLineColor(prob);
  const width = calculateLineWidth(prob);
  return { color, width };
}

function calculateLineWidth(prob) {
  if (prob <= 0.001) return 0;
  if (prob <= 0.1) return 2;
  if (prob <= 0.2) return 4;
  if (prob <= 0.3) return 6;
  if (prob <= 0.4) return 8;
  if (prob <= 0.5) return 10;
  if (prob <= 0.6) return 12;
  if (prob <= 0.7) return 14;
  if (prob <= 0.8) return 16;
  if (prob <= 0.9) return 18;
  return 20; // for prob > 0.95
}


// Gaussian PDF function
function gaussian(x, center, sigma, amplitude) {
    if (wasmReady) {
        return wasmGaussian(x, center, sigma, amplitude);
    } else {
        // Fallback to JS implementation
        return amplitude * (1 / (Math.sqrt(2 * Math.PI) * sigma)) * Math.exp(-((x - center) ** 2) / (2 * sigma * sigma));
    }
}
  


// ============================================================================
// COMPLETE HYBRID OVERLAP CALCULATION IMPLEMENTATION
// ============================================================================



//  ENHANCED ERASURE CHECK 
function isErased(x, threshold) {
    if (threshold === 0) return false;
    
    if (threshold > 0) {
        return x >= -threshold && x <= threshold;
    } else {
        return x <= threshold;
    }
}

// FINAL CORRECTED MAIN OVERLAP CALCULATION FUNCTION


// Function to update the plot and compute the overlap area
async function updatePlot() {
    if (isUpdating) {
        pendingUpdate = true;
        return;
    }
    
    isUpdating = true;
    const startTime = performance.now();
    
    try {
        if (!plotDiv) return;
        
        // Use dynamic window calculation
        const dynamicWindow = calculateDynamicWindow(sigma1, sigma2, amplitude1, amplitude2);
        
        if (autoAdjustX) {
            xStart = dynamicWindow.xStart;
            xEnd = dynamicWindow.xEnd;
            autoAdjustX = false;
            capacityGraphNeedsUpdate = true;
        }
        
        const calculationWindow = { xStart: xStart, xEnd: xEnd };
        
        // Single heavy calculation for main overlap
        console.log('🚀 Starting main overlap calculation...');
        const overlapResult = wasmReady ? 
            wasmCalculateOverlap(sigma1, sigma2, amplitude1, amplitude2, threshold, calculationWindow.xStart, calculationWindow.xEnd) :
            calculateCorrectOverlapImprovedWithWindow_JS(sigma1, sigma2, amplitude1, amplitude2, threshold, calculationWindow);
        
        // Update all variables from the single calculation
        updateVariablesFromOverlapResult(overlapResult, calculationWindow);
        
        // Generate plot data efficiently
        const plotData = generatePlotData(calculationWindow);
        
        // Update Plotly plot
        await updatePlotlyChart(plotData);
        
        // Schedule capacity graph update separately if needed
        if (showChannelCapacity && capacityGraphNeedsUpdate) {
            debouncedCapacityUpdate();
        }
        
        const endTime = performance.now();
        console.log(`📊 Main plot update: ${(endTime - startTime).toFixed(1)}ms ${wasmReady ? '(WASM)' : '(JS)'}`);
        
    } finally {
        isUpdating = false;
        
        // If there's a pending update, schedule it
        if (pendingUpdate) {
            pendingUpdate = false;
            setTimeout(updatePlot, 10);
        }
    }
}


function generatePlotData(calculationWindow) {
    const step = Math.min(0.001, Math.min(sigma1, sigma2) / 100);
    
    // Use fewer points for better performance, but maintain quality
    const targetPoints = 1000;
    const actualStep = (calculationWindow.xEnd - calculationWindow.xStart) / targetPoints;
    const useStep = Math.max(step, actualStep);
    
    const xValues = [];
    const f1Values = [];
    const f2Values = [];
    const minValues = [];
    const erasureRegionValues = [];
    const upperErasureRegionValues = [];
    const overlapF1Above = [];
    const overlapF2Above = [];
    
    for (let x = calculationWindow.xStart; x <= calculationWindow.xEnd; x += useStep) {
        xValues.push(x);
        const f1 = gaussian(x, -1, sigma1, amplitude1);
        const f2 = gaussian(x, 1, sigma2, amplitude2);
        f1Values.push(f1);
        f2Values.push(f2);
        minValues.push(Math.min(f1, f2));
        
        const inErasureRegion = isErased(x, threshold);
        erasureRegionValues.push(inErasureRegion ? Math.max(f1, f2) : 0);
        
        // MODIFIED: Logic to calculate the outer erasure region fill
        let inUpperErasure = false;
        if (mode === 'impulsive') {
            const absX = Math.abs(x);
            // The region is now from alpha outwards to infinity
            if (absX >= alphaThreshold) {
                inUpperErasure = true;
            }
        }
        upperErasureRegionValues.push(inUpperErasure ? Math.max(f1, f2) : 0);

        if (!inErasureRegion && f1 > 0 && f2 > 0) {
            const overlapValue = Math.min(f1, f2);
            if (f1 > f2) {
                overlapF1Above.push(0);
                overlapF2Above.push(overlapValue);
            } else {
                overlapF1Above.push(overlapValue);
                overlapF2Above.push(0);
            }
        } else {
            overlapF1Above.push(0);
            overlapF2Above.push(0);
        }
    }
    
    return {
        xValues,
        f1Values,
        f2Values,
        minValues,
        erasureRegionValues,
        upperErasureRegionValues,
        overlapF1Above,
        overlapF2Above
    };
}

// Optimized Plotly update
async function updatePlotlyChart(plotData) {
    const { xValues, f1Values, f2Values, erasureRegionValues, upperErasureRegionValues, overlapF1Above, overlapF2Above } = plotData;
    
    const traces = [
        {
            x: xValues,
            y: f1Values,
            mode: 'lines',
            name: 'Signal -1',
            line: { color: '#4287f5', width: 2.5 },
            hovertemplate: 'Signal -1<br>x=%{x}<br>y=%{y}<extra></extra>'
        },
        {
            x: xValues,
            y: f2Values,
            mode: 'lines',
            name: 'Signal 1',
            line: { color: '#f54242', width: 2.5 },
            hovertemplate: 'Signal 1<br>x=%{x}<br>y=%{y}<extra></extra>'
        },
        {
            x: xValues,
            y: overlapF1Above,
            fill: 'tozeroy',
            fillcolor: 'rgba(207, 159, 255, 0.4)',
            line: { color: 'rgba(0,0,0,0)', width: 0 },
            name: 'Bit flip (Signal -1 → 1)',
            showlegend: true,
            mode: 'none',
            hoverinfo: 'skip'
        },
        {
            x: xValues,
            y: overlapF2Above,
            fill: 'tozeroy',
            fillcolor: 'rgba(255, 105, 180, 0.4)',
            line: { color: 'rgba(0,0,0,0)', width: 0 },
            name: 'Bit flip (Signal 1 → -1)',
            showlegend: true,
            mode: 'none',
            hoverinfo: 'skip'
        },
        {
            x: xValues,
            y: erasureRegionValues,
            mode: 'lines',
            name: 'Erasure Region',
            fill: 'tozeroy',
            fillcolor: 'rgba(46, 204, 113, 0.3)',
            line: { color: '#2ecc71', width: 1.5 },
            hoverinfo: 'skip'
        }
    ];
    
    if (mode === 'impulsive') {
        traces.push({
            x: xValues,
            y: upperErasureRegionValues,
            mode: 'none',
            fill: 'tozeroy',
            fillcolor: 'rgba(46, 204, 113, 0.3)',
            name: 'Upper Erasure Area',
            showlegend: false,
            hoverinfo: 'skip'
        });
    }

    if (impulsiveNoiseMode) {
        const xRange = traces[0].x;
        const impulsiveNoiseY = generateImpulsiveNoiseData(xRange);
        const currentColor = getImpulsiveNoiseColor(impulsiveNoiseParams.colorPhase);
        
        traces.push({
            x: xRange,
            y: impulsiveNoiseY,
            type: 'scatter',
            mode: 'lines',
            name: 'Impulsive Noise',
            line: {
                color: currentColor,
                width: 4
            },
            opacity: 0.7,
            hovertemplate: 'Impulsive Noise<br>x: %{x:.2f}<br>y: %{y:.4f}<extra></extra>'
        });
    }

    // Add threshold lines
    const maxY = Math.max(...f1Values, ...f2Values);
    traces.push(
        {
            x: [-threshold, -threshold],
            y: [0, maxY],
            mode: 'lines',
            name: '-Erasure Threshold (-τ)',
            line: { color: '#ffcc00', dash: 'dash', width: 2 },
            hoverinfo: 'skip'
        },
        {
            x: [threshold, threshold],
            y: [0, maxY],
            mode: 'lines',
            name: 'Erasure Threshold (τ)',
            line: { color: '#ffcc00', dash: 'dash', width: 2 },
            hoverinfo: 'skip'
        }
    );

    // MODIFIED: Conditionally add the upper erasure threshold lines with the new color
    if (mode === 'impulsive') {
        traces.push(
            {
                x: [-alphaThreshold, -alphaThreshold],
                y: [0, maxY],
                mode: 'lines',
                name: '-Upper Erasure Threshold (-α)',
                line: { color: '#FF6600', dash: 'dash', width: 2 }, // Orange dashed line
                hoverinfo: 'skip'
            },
            {
                x: [alphaThreshold, alphaThreshold],
                y: [0, maxY],
                mode: 'lines',
                name: 'Upper Erasure Threshold (α)',
                line: { color: '#FF6600', dash: 'dash', width: 2 }, // Orange dashed line
                hoverinfo: 'skip'
            }
        );
    }
    
    const layout = {
        title: 'Gaussian Distributions and Error Analysis',
        xaxis: {
            title: { text: 'Received Signal (Sent + Noise)', font: { size: 14, color: 'white' } },
            dtick: 1,
            tickmode: 'linear',
            range: [xStart, xEnd],
            fixedrange: false,
            gridcolor: 'rgba(255, 255, 255, 0.1)',
            zerolinecolor: 'rgba(255, 255, 255, 0.2)'
        },
        yaxis: { 
            title: { text: 'Probability Density', font: { size: 14, color: 'white' } },
            gridcolor: 'rgba(255, 255, 255, 0.1)',
            autorange: true,
            fixedrange: false,
            zerolinecolor: 'rgba(255, 255, 255, 0.2)'
        },
        showlegend: true,
        autosize: true,
        margin: { t: 50, l: 50, r: 50, b: 50 },
        paper_bgcolor: 'rgba(255, 255, 255, 0.05)',
        plot_bgcolor: 'rgba(255, 255, 255, 0.02)',
        font: { color: 'rgba(255, 255, 255, 0.9)', size: 12 },
        legend: {
            font: { size: Math.max(4, window.innerWidth * 0.01) },
            tracegroupgap: 5,
            bgcolor: 'rgba(255, 255, 255, 0.1)',
            bordercolor: 'rgba(255, 255, 255, 0.2)',
            borderwidth: 1
        },
        dragmode: 'zoom',
        staticPlot: false,
        responsive: true
    };
    
    const config = {
        responsive: true,
        displayModeBar: true,
        modeBarButtonsToRemove: ['select2d', 'lasso2d'],
        displayRatio: 1.6,
        staticPlot: false,
        toImageButtonOptions: {
            format: 'png',
            filename: 'gaussian_analysis',
            height: 600,
            width: 800,
            scale: 1
        },
        showTips: true,
        showAxisDragHandles: true,
        showAxisRangeEntryBoxes: true
    };
    
    await Plotly.react(plotDiv, traces, layout, config);
}

function debugTauGraph() {
  console.log('🔍 Tau Graph Debug Info:');
  console.log('Min Point:', tauGraphMinPoint);
  console.log('Max Point:', tauGraphMaxPoint);
  console.log('Operating Point:', tauOperatingPoint);
  console.log('Current tau value:', getCurrentTauValue());
  console.log('Threshold:', threshold);
  console.log('X Max:', tauGraphXMax);
  console.log('Y Max:', tauGraphYMax);
}
  
function updateVariablesFromOverlapResult(overlapResult, calculationWindow) {
    if (wasmReady) {
        // WASM result processing
        blueOverlapComponent = overlapResult.blue_flip_area;
        redOverlapComponent = overlapResult.red_flip_area;
        totalBitflip = overlapResult.total_bitflip;
        totalErasure = overlapResult.total_erasure;
        
        const totalF1Mass = overlapResult.total_f1_mass;
        const totalF2Mass = overlapResult.total_f2_mass;
        const totalMass = overlapResult.total_mass;
        
        // Calculate probabilities
        errorProbability = totalMass > 0 ? totalBitflip / totalMass : 0;
        erasureProbability = totalMass > 0 ? totalErasure / totalMass : 0;
        correctProbability = 1 - errorProbability - erasureProbability;

        // Calculate intrinsic probabilities
        intrinsicErrorProbability = totalMass > 0 ? totalBitflip / totalMass : 0;
        intrinsicErasureProbability = totalMass > 0 ? totalErasure / totalMass : 0;

        const liveMass = totalMass - totalErasure;
        const p_conditional = liveMass > 0 ? totalBitflip / liveMass : 0;
        if (baselineP === null || threshold === 0) baselineP = p_conditional;

        // Per-signal component calculations
        bitflipBlueComponent = totalF1Mass > 0 ? overlapResult.blue_flip_area / totalF1Mass : 0;
        bitflipRedComponent = totalF2Mass > 0 ? overlapResult.red_flip_area / totalF2Mass : 0;
        erasureBlueComponent = totalF1Mass > 0 ? overlapResult.f1_erasure_area / totalF1Mass : 0;
        erasureRedComponent = totalF2Mass > 0 ? overlapResult.f2_erasure_area / totalF2Mass : 0;
        correctBECBlue = totalF1Mass > 0 ? overlapResult.f1_correct_area / totalF1Mass : 0;
        correctBECRed = totalF2Mass > 0 ? overlapResult.f2_correct_area / totalF2Mass : 0;

        // Global proportion calculations
        bitflipBlueComponentOfTotal = totalBitflip > 0 ? overlapResult.blue_flip_area / totalBitflip : 0;
        bitflipRedComponentOfTotal = totalBitflip > 0 ? overlapResult.red_flip_area / totalBitflip : 0;
        erasureBlueComponentOfTotal = totalErasure > 0 ? overlapResult.f1_erasure_area / totalErasure : 0;
        erasureRedComponentOfTotal = totalErasure > 0 ? overlapResult.f2_erasure_area / totalErasure : 0;

        const totalCorrect = overlapResult.total_correct;
        correctBlueComponentOfTotal = totalCorrect > 0 ? overlapResult.f1_correct_area / totalCorrect : 0;
        correctRedComponentOfTotal = totalCorrect > 0 ? overlapResult.f2_correct_area / totalCorrect : 0;

        // Derived calculations
        bitflipBlueComponentOfBlue = bitflipBlueComponent;
        bitflipRedComponentOfRed = bitflipRedComponent;
        erasureBlueComponentOfBlue = erasureBlueComponent;
        erasureRedComponentOfRed = erasureRedComponent;
        correctBlueComponentOfBlue = 1 - bitflipBlueComponent - erasureBlueComponent;
        correctRedComponentOfRed = 1 - bitflipRedComponent - erasureRedComponent;

        // Update area variables
        totalAreaBlue = totalF1Mass; 
        totalAreaRed = totalF2Mass;
        totalArea = totalAreaBlue + totalAreaRed;
        correctAreaBlue = overlapResult.f1_correct_area;
        correctAreaRed = overlapResult.f2_correct_area;  
        correctArea = correctAreaBlue + correctAreaRed;

        // Update channel capacity
        currentCapacity = (1 - binaryEntropy(p_conditional)) * (1 - erasureProbability);
        
        // For visualization: update overlapArea
        overlapArea = overlapResult.total_bitflip;
    }
    // ... (keep existing JS fallback logic)
}


onMount(async () => {
    try {
        // Initialize WASM first
        await init();
        wasmReady = true;
        console.log('✅ WASM module loaded successfully!');
        console.log('✅ WASM test:', test_wasm());
        
        
        // Test the WASM gaussian function
        const testResult = wasmGaussian(0, 0, 1, 1);
        console.log('✅ WASM Gaussian test result:', testResult);
        
    } catch (error) {
        console.warn('⚠️ WASM failed to load, using JS fallback:', error);
        wasmReady = false;
    }
    
    // Wait for DOM to be ready
    setTimeout(() => {
        // Add listeners after initial plot is ready
        if (plotDiv) {
            plotDiv.addEventListener("wheel", handleTrackpadScroll);
            plotDiv.addEventListener("mousemove", trackMousePosition);
        }
    }, 200);
    
    updatePlot();
    checkExplanationsVisibility();
    initializeExplanation();

});

function validateOverlapCalculation(sigma1, sigma2, amplitude1, amplitude2, threshold) {
    const intersections = findIntersectionsAlgebraic(sigma1, sigma2, amplitude1, amplitude2);
    
    console.group('Overlap Calculation Validation');
    console.log('Parameters:', { sigma1, sigma2, amplitude1, amplitude2, threshold });
    console.log('Intersections:', intersections);
    
    // Test intersection accuracy
    intersections.forEach((x, i) => {
        const f1 = gaussian(x, -1, sigma1, amplitude1);
        const f2 = gaussian(x, 1, sigma2, amplitude2);
        console.log(`Intersection ${i + 1}: x=${x.toFixed(6)}, f1=${f1.toFixed(8)}, f2=${f2.toFixed(8)}, diff=${Math.abs(f1-f2).toFixed(10)}`);
    });
    
    console.groupEnd();
}


// Track mouse position for zooming
let lastMouseX = 0;
let lastMouseY = 0;
  
function trackMousePosition(event) {
    // Store normalized mouse position (0-1) within the plot
    lastMouseX = event.offsetX / plotDiv.clientWidth;
    lastMouseY = event.offsetY / plotDiv.clientHeight;
}
  
function handleTrackpadScroll(event) {
  event.preventDefault();
  
  // Calculate the x position within the plot coordinates
  const mouseX = lastMouseX * (xEnd - xStart) + xStart;
  
    if (event.ctrlKey || event.metaKey) {
      // Zooming (CTRL/CMD + Scroll)
      // Simple zoom logic with balanced in/out speed
      if (event.deltaY > 0) {
        // Zoom out - expand the view
        const zoomScale = 1.05;
        const distFromLeft = mouseX - xStart;
        const distFromRight = xEnd - mouseX;
        
        xStart = mouseX - distFromLeft * zoomScale;
        xEnd = mouseX + distFromRight * zoomScale;
      } else {
        // Zoom in - narrow the view
        const zoomScale = 0.95;
        const distFromLeft = mouseX - xStart;
        const distFromRight = xEnd - mouseX;
        
        xStart = mouseX - distFromLeft * zoomScale;
        xEnd = mouseX + distFromRight * zoomScale;
      }
    } else {
      // Panning - delta represents the scroll amount
      const rangeSize = xEnd - xStart;
      const panAmount = rangeSize * 0.01; 
      
      // Pan left or right based on deltaX if available, otherwise use deltaY
      const delta = event.deltaX || event.deltaY;
      const direction = delta > 0 ? 1 : -1;
      
      xStart += direction * panAmount;
      xEnd += direction * panAmount;
    }
  
    updatePlot();
}
  
function validateSigma1(event) {
  const oldValue = sigma1;
  sigma1 = Math.min(5, Math.max(0.1, parseFloat(event.target.value) || 1));
  
  if (mode === 'baseline' || mode === 'impulsive') { // 👈 Changed this line
    sigma2 = sigma1;
  }
  
  if (oldValue !== sigma1) {
    autoAdjustX = true;
    fastPreviewUpdate();
    debouncedUpdatePlot();
  }
}


function validateSigma2(event) {
    if (mode === 'normal') {
        const oldValue = sigma2;
        sigma2 = Math.min(5, Math.max(0.1, parseFloat(event.target.value) || 1));
        
        if (oldValue !== sigma2) {
            autoAdjustX = true;
            fastPreviewUpdate();
            debouncedUpdatePlot();
        }
    }
}

function validateAmplitude1(event) {
    if (mode === 'normal') {
        const oldValue = amplitude1;
        amplitude1 = Math.min(5, Math.max(0.1, parseFloat(event.target.value) || 1));
        
        if (oldValue !== amplitude1) {
            fastPreviewUpdate();
            debouncedUpdatePlot();
        }
    }
}

function validateAmplitude2(event) {
    if (mode === 'normal') {
        const oldValue = amplitude2;
        amplitude2 = Math.min(5, Math.max(0.1, parseFloat(event.target.value) || 1));
        
        if (oldValue !== amplitude2) {
            fastPreviewUpdate();
            debouncedUpdatePlot();
        }
    }
}

function validateThreshold(event) {
    const inputValue = parseFloat(event.target.value);
    
    // Allow empty input while typing
    if (event.target.value === '' || isNaN(inputValue)) {
        return; // Don't update threshold while user is still typing
    }
    
    const oldValue = threshold;
    const newValue = Math.min(20, Math.max(0, inputValue));
    
    // Always update threshold for valid values, even if the same
    if (!isNaN(newValue)) {
        threshold = newValue;
        // Force update even if value hasn't changed to ensure reactivity
        fastPreviewUpdate();
        debouncedUpdatePlot();
    }
}
  
  // Function to handle trackpad gestures on sliders
function handleSliderWheel(event, sliderType) {
  event.preventDefault();

  // Don't allow amplitude adjustments in baseline mode
  if (mode === 'baseline' && (sliderType === 'amplitude1' || sliderType === 'amplitude2')) {
    return;
  }

  // Don't allow independent sigma2 adjustments in baseline mode
  if (mode === 'baseline' && sliderType === 'sigma2') {
    return;
  }

  // Determine direction from wheel event
  const delta = event.deltaX || event.deltaY;
  const direction = delta > 0 ? -1 : 1; // -1 to decrease, 1 to increase

  // Get the exact step size from the dropdown
  const currentStepSize = parseFloat(stepSize);

  // Apply different adjustment factors based on step size
  let adjustmentFactor;
  if (currentStepSize >= 1) {
    adjustmentFactor = 0.51;
  } else {
    adjustmentFactor = 0.8;
  }

  const adjustmentAmount = currentStepSize * adjustmentFactor;

  // Apply changes based on slider type
  switch(sliderType) {
    case 'sigma1':
      sigma1 = Math.min(5, Math.max(0.1, sigma1 + direction * adjustmentAmount));
      sigma1 = roundToStepPrecision(sigma1, currentStepSize);
      
      if (mode === 'baseline' || mode === 'impulsive') { // 👈 Changed this line
        sigma2 = sigma1;
      }
      
      validateSigma1({ target: { value: sigma1 } });
      break;
    case 'sigma2':
      if (mode === 'normal') {
        sigma2 = Math.min(5, Math.max(0.1, sigma2 + direction * adjustmentAmount));
        sigma2 = roundToStepPrecision(sigma2, currentStepSize);
        validateSigma2({ target: { value: sigma2 } });
      }
      break;
    case 'amplitude1':
      if (mode === 'normal') {
        amplitude1 = Math.min(5, Math.max(0.1, amplitude1 + direction * adjustmentAmount));
        amplitude1 = roundToStepPrecision(amplitude1, currentStepSize);
        validateAmplitude1({ target: { value: amplitude1 } });
      }
      break;
    case 'amplitude2':
      if (mode === 'normal') {
        amplitude2 = Math.min(5, Math.max(0.1, amplitude2 + direction * adjustmentAmount));
        amplitude2 = roundToStepPrecision(amplitude2, currentStepSize);
        validateAmplitude2({ target: { value: amplitude2 } });
      }
      break;
    case 'threshold':
      threshold = Math.min(20, Math.max(0, threshold + direction * adjustmentAmount));
      threshold = roundToStepPrecision(threshold, currentStepSize);
      validateThreshold({ target: { value: threshold } });
      break;
    case 'alphaThreshold':
      // Alpha is now independent, but we'll still clamp it to its own valid range 0-20.
      alphaThreshold = Math.min(20, Math.max(0, alphaThreshold + direction * adjustmentAmount));
      alphaThreshold = roundToStepPrecision(alphaThreshold, currentStepSize);
      validateAlphaThreshold({ target: { value: alphaThreshold } });
      break;
  }
    fastPreviewUpdate();
    debouncedUpdatePlot();
}
  
  // Helper function to round a value to precision matching the step size
function roundToStepPrecision(value, stepSize) {
    // Determine number of decimal places in step size
    const stepStr = stepSize.toString();
    const decimalPlaces = stepStr.includes('.') ? 
                          stepStr.split('.')[1].length : 
                          0;
  
    // Round to that many decimal places
    const multiplier = Math.pow(10, decimalPlaces);
    return Math.round(value * multiplier) / multiplier;
}
  
  // Handler for any updates that need plot refresh
function handleUpdate() {
    updatePlot();
    
    // Add a delayed resize sequence
    setTimeout(() => {
      if (plotDiv) {
        // Force Plotly to detect new container size
        Plotly.relayout(plotDiv, {
          autosize: false
        });
        
        // Final resize after relayout
        setTimeout(() => {
          Plotly.Plots.resize(plotDiv);
        }, 100);
      }
    }, 100);
  }


// Begin BCH

function logMultinomialCoefficient(n, e, s, remaining) {
    if (e + s + remaining !== n || e < 0 || s < 0 || remaining < 0) {
        return Number.NEGATIVE_INFINITY;
    }
    
    // Use logarithmic calculation to prevent overflow
    let logResult = 0;
    
    // Calculate log(n!)
    for (let i = 1; i <= n; i++) {
        logResult += Math.log(i);
    }
    
    // Subtract log(e!)
    for (let i = 1; i <= e; i++) {
        logResult -= Math.log(i);
    }
    
    // Subtract log(s!)
    for (let i = 1; i <= s; i++) {
        logResult -= Math.log(i);
    }
    
    // Subtract log(remaining!)
    for (let i = 1; i <= remaining; i++) {
        logResult -= Math.log(i);
    }
    
    return logResult;
}

function safeLogPow(p, k) {
    // Returns ln(p^k) handling edge cases:
    //  - if k == 0: p^0 = 1 => ln(1) = 0 (even when p == 0)
    //  - if p == 0 and k > 0: term is 0 => ln(0) = -inf (will be ignored in log-sum)
    if (k === 0) {
        return 0.0;
    } else if (p === 0.0) {
        return Number.NEGATIVE_INFINITY;
    } else {
        return k * Math.log(p);
    }
}

function updateBCHParameters() {
  bchN = Math.pow(2, bchM) - 1;
  bchK = Math.max(0, bchN - bchM * bchT);
  bchD = 2 * bchT + 1;
  bchRate = bchK > 0 ? bchK / bchN : 0;
  
  if (showBCH) {
    calculateBCHPerformance();
  }
}


function updateBCHParametersWithGraph() {
    updateBCHParameters(); // Your existing function
    if (showBCH) {
        debouncedBCHGraphUpdate();
    }
}

function validateBCHM(event) {
  const newValue = Math.min(10, Math.max(1, parseInt(event.target.value) || 4));
  if (newValue !== bchM) {
    bchM = newValue;
    updateBCHParametersWithGraph(); // Changed from updateBCHParameters
  }
}

function validateBCHT(event) {
  const newValue = Math.min(20, Math.max(0, parseInt(event.target.value) || 2));
  if (newValue !== bchT) {
    bchT = newValue;
    updateBCHParametersWithGraph(); // Changed from updateBCHParameters
  }
}

function generateBCHvsTauData(sigma1, sigma2, amplitude1, amplitude2, bchM, bchT) {
    const N = 50;
    const maxThreshold = 20;
    
    const window = {
        xStart: xStart,
        xEnd: xEnd
    };
    
    if (wasmReady) {
        console.log('🚀 Using WASM for BCH vs Tau calculation with dynamic X-axis and min/max tracking');
        
        try {
            const wasmResult = wasmGenerateBCHTauCurve(
                sigma1, sigma2, amplitude1, amplitude2, 
                bchM, bchT,
                window.xStart, window.xEnd, 
                N, maxThreshold
            );
            
            const tauValues = wasmResult.get_tau_values();
            const successRates = wasmResult.get_success_rates();
            const errorRates = wasmResult.get_error_rates();
            const effectiveCapacities = wasmResult.get_effective_capacities();
            
            // Calculate dynamic X-axis range using the data from WASM
            const { baseXMax, finalXMax } = calculateBCHDynamicXRange(
                tauValues, successRates, errorRates, effectiveCapacities
            );
            
            bchBaseXMax = baseXMax;
            bchFinalXMax = finalXMax;
            bchGraphXMax = finalXMax;
            
            // FIND MIN/MAX POINTS within BASE RANGE ONLY (like other graphs)
            let minSuccess = Infinity, maxSuccess = -Infinity;
            let minError = Infinity, maxError = -Infinity;
            let minCapacity = Infinity, maxCapacity = -Infinity;
            
            let minSuccessPoint = null, maxSuccessPoint = null;
            let minErrorPoint = null, maxErrorPoint = null;
            let minCapacityPoint = null, maxCapacityPoint = null;
            
            for (let i = 0; i < tauValues.length; i++) {
                const tau = tauValues[i];
                
                // Only consider points within BASE RANGE for min/max (like other graphs)
                if (tau <= baseXMax) {
                    const successRate = successRates[i];
                    const errorRate = errorRates[i];
                    const capacity = effectiveCapacities[i];
                    
                    // Track success rate min/max
                    if (successRate < minSuccess) {
                        minSuccess = successRate;
                        minSuccessPoint = {
                            tau: tau,
                            value: successRate,
                            // Use FINAL range for coordinates (consistent with other graphs)
                            x: 50 + (tau / finalXMax) * 200,
                            y: 170 - (successRate / wasmResult.max_success_rate) * 120
                        };
                    }
                    if (successRate > maxSuccess) {
                        maxSuccess = successRate;
                        maxSuccessPoint = {
                            tau: tau,
                            value: successRate,
                            x: 50 + (tau / finalXMax) * 200,
                            y: 170 - (successRate / wasmResult.max_success_rate) * 120
                        };
                    }
                    
                    // Track error rate min/max
                    if (errorRate < minError) {
                        minError = errorRate;
                        minErrorPoint = {
                            tau: tau,
                            value: errorRate,
                            x: 50 + (tau / finalXMax) * 200,
                            y: 170 - (errorRate / wasmResult.max_error_rate) * 120
                        };
                    }
                    if (errorRate > maxError) {
                        maxError = errorRate;
                        maxErrorPoint = {
                            tau: tau,
                            value: errorRate,
                            x: 50 + (tau / finalXMax) * 200,
                            y: 170 - (errorRate / wasmResult.max_error_rate) * 120
                        };
                    }
                    
                    // Track capacity min/max
                    if (capacity < minCapacity) {
                        minCapacity = capacity;
                        minCapacityPoint = {
                            tau: tau,
                            value: capacity,
                            x: 50 + (tau / finalXMax) * 200,
                            y: 170 - (capacity / wasmResult.max_effective_capacity) * 120
                        };
                    }
                    if (capacity > maxCapacity) {
                        maxCapacity = capacity;
                        maxCapacityPoint = {
                            tau: tau,
                            value: capacity,
                            x: 50 + (tau / finalXMax) * 200,
                            y: 170 - (capacity / wasmResult.max_effective_capacity) * 120
                        };
                    }
                }
            }
            
            // Store min/max points globally
            bchSuccessMinPoint = minSuccessPoint;
            bchSuccessMaxPoint = maxSuccessPoint;
            bchErrorMinPoint = minErrorPoint;
            bchErrorMaxPoint = maxErrorPoint;
            bchCapacityMinPoint = minCapacityPoint;
            bchCapacityMaxPoint = maxCapacityPoint;
            
            const result = {
                tauValues: Array.from(tauValues),
                successRates: Array.from(successRates),
                errorRates: Array.from(errorRates),
                effectiveCapacities: Array.from(effectiveCapacities),
                maxSuccessRate: Math.max(wasmResult.max_success_rate, 0.1),
                maxErrorRate: Math.max(wasmResult.max_error_rate, 0.1),
                maxEffectiveCapacity: Math.max(wasmResult.max_effective_capacity, 0.1),
                maxTau: finalXMax,
                baseXMax,
                finalXMax,
                bchN: wasmResult.bch_n,
                bchK: wasmResult.bch_k,
                bchD: wasmResult.bch_d,
                bchRate: wasmResult.bch_rate
            };
            
            console.log(`📊 WASM BCH: Base=${baseXMax.toFixed(2)}, Display=${finalXMax.toFixed(2)}, Min/Max from base range`);
            
            return result;
            
        } catch (error) {
            console.error('❌ WASM BCH calculation failed:', error);
            console.log('⚠️ Falling back to JS implementation');
            return generateBCHvsTauData_JS(sigma1, sigma2, amplitude1, amplitude2, bchM, bchT);
        }
    } else {
        console.log('⚠️ Using JS fallback for BCH vs Tau calculation with dynamic X-axis and min/max tracking');
        return generateBCHvsTauData_JS(sigma1, sigma2, amplitude1, amplitude2, bchM, bchT);
    }
}


function calculateBCHDynamicXRange(tauValues, successRates, errorRates, effectiveCapacities) {
    // Find the algorithmically-determined relevant range (base range)
    let lastRelevantTau = 0;
    let previousSuccessRate = null;
    let previousErrorRate = null;
    let previousCapacity = null;
    const stabilityThreshold = 0.001; // Threshold for significant change
    
    // FIXED: Also track when performance becomes very good (near optimal)
    let optimalPerformanceThreshold = 0.95; // When success rate is > 95%
    let firstOptimalTau = Infinity;
    
    for (let i = 0; i < tauValues.length; i++) {
        const currentTau = tauValues[i];
        const currentSuccess = successRates[i];
        const currentError = errorRates[i];
        const currentCapacity = effectiveCapacities[i];
        
        // Track when we first reach optimal performance
        if (currentSuccess > optimalPerformanceThreshold && firstOptimalTau === Infinity) {
            firstOptimalTau = currentTau;
        }
        
        if (previousSuccessRate !== null) {
            // Check for significant changes in any metric
            const successChange = Math.abs(currentSuccess - previousSuccessRate);
            const errorChange = Math.abs(currentError - previousErrorRate);
            const capacityChange = Math.abs(currentCapacity - previousCapacity);
            
            // FIXED: More aggressive detection of relevant range end
            // If any metric is still changing significantly, extend the relevant range
            if (successChange > stabilityThreshold || 
                errorChange > stabilityThreshold || 
                capacityChange > stabilityThreshold) {
                lastRelevantTau = currentTau;
            }
        }
        
        previousSuccessRate = currentSuccess;
        previousErrorRate = currentError;
        previousCapacity = currentCapacity;
    }
    
    // FIXED: Use the earlier of: when metrics stabilize OR when performance becomes optimal
    const algorithmicRelevantTau = Math.min(lastRelevantTau, firstOptimalTau);
    
    // FIXED: Calculate base range with much smaller minimum and adaptive sizing
    const baseXMax = Math.max(0.5, algorithmicRelevantTau * 1.1); // Smaller minimum
    
    // FIXED: For strong codes (high success rate), shrink the range more aggressively
    const maxSuccessRate = Math.max(...successRates);
    let rangeShrinkFactor = 1.0;
    
    if (maxSuccessRate > 0.99) {
        rangeShrinkFactor = 0.6; // Strong codes need smaller range
    } else if (maxSuccessRate > 0.95) {
        rangeShrinkFactor = 0.8; // Moderately strong codes
    }
    
    const adjustedBaseXMax = Math.max(0.5, baseXMax * rangeShrinkFactor);
    
    // Determine final display range (expands for current tau visibility)
    let finalXMax;
    if (threshold <= adjustedBaseXMax) {
        finalXMax = Math.max(adjustedBaseXMax, 1.0); // Ensure minimum visibility of 1.0
    } else {
        // Expand to show current tau with margin
        finalXMax = threshold * 1.15;
    }
    
    // Additional safety: if base range is very small, expand it slightly
    if (adjustedBaseXMax < 1.0) {
        finalXMax = Math.max(finalXMax, 1.5); // Ensure decent visibility
    }
    
    // IMPORTANT: Never collapse below the adjusted base relevant range
    finalXMax = Math.max(finalXMax, adjustedBaseXMax);
    
    console.log(`📊 BCH X-axis: Algorithmic=${algorithmicRelevantTau.toFixed(2)}, Base=${adjustedBaseXMax.toFixed(2)}, Final=${finalXMax.toFixed(2)}, Current τ=${threshold.toFixed(2)}, MaxSuccess=${maxSuccessRate.toFixed(3)}`);
    
    return { baseXMax: adjustedBaseXMax, finalXMax };
}

function getBCHMinMaxPoints(mode) {
    switch (mode) {
        case 'success':
            return { min: bchSuccessMinPoint, max: bchSuccessMaxPoint };
        case 'error':
            return { min: bchErrorMinPoint, max: bchErrorMaxPoint };
        case 'capacity':
            return { min: bchCapacityMinPoint, max: bchCapacityMaxPoint };
        default:
            return { min: null, max: null };
    }
}

function generateBCHvsTauData_JS(sigma1, sigma2, amplitude1, amplitude2, bchM, bchT) {
    const N = 50;
    const maxThreshold = 20;
    
    const window = {
        xStart: xStart,
        xEnd: xEnd
    };
    
    const tauValues = [];
    const successRates = [];
    const errorRates = [];
    const effectiveCapacities = [];
    
    // Calculate BCH parameters
    const bchN = Math.pow(2, bchM) - 1;
    const bchK = Math.max(0, bchN - bchM * bchT);
    const bchD = 2 * bchT + 1;
    const bchRate = bchK > 0 ? bchK / bchN : 0;
    
    if (bchK <= 0) {
        // Reset min/max points for invalid parameters
        bchSuccessMinPoint = null;
        bchSuccessMaxPoint = null;
        bchErrorMinPoint = null;
        bchErrorMaxPoint = null;
        bchCapacityMinPoint = null;
        bchCapacityMaxPoint = null;
        
        return { 
            tauValues: [], 
            successRates: [], 
            errorRates: [], 
            effectiveCapacities: [],
            maxSuccessRate: 1,
            maxErrorRate: 1,
            maxEffectiveCapacity: 1,
            maxTau: 20,
            baseXMax: 20,
            finalXMax: 20,
            bchN,
            bchK,
            bchD,
            bchRate
        };
    }
    
    let maxSuccessRate = 0;
    let maxErrorRate = 0;
    let maxEffectiveCapacity = 0;
    
    // Generate data points
    for (let i = 0; i <= N; i++) {
        const testThreshold = (i / N) * maxThreshold;
        tauValues.push(testThreshold);
        
        // Calculate channel performance at this threshold
        const result = calculateCapacityAtThreshold(sigma1, sigma2, amplitude1, amplitude2, testThreshold, window);
        const channelErrorProb = result.errorProbability;
        const channelErasureProb = result.erasureProbability;
        
        // Calculate BCH success probability
        const successProb = calculateBCHSuccessProbability_JS(channelErrorProb, channelErasureProb, bchN, bchD);
        const errorRate = 1 - successProb;
        const effectiveCapacity = bchRate * successProb;
        
        successRates.push(successProb);
        errorRates.push(errorRate);
        effectiveCapacities.push(effectiveCapacity);
        
        maxSuccessRate = Math.max(maxSuccessRate, successProb);
        maxErrorRate = Math.max(maxErrorRate, errorRate);
        maxEffectiveCapacity = Math.max(maxEffectiveCapacity, effectiveCapacity);
    }
    
    // Calculate dynamic X-axis range
    const { baseXMax, finalXMax } = calculateBCHDynamicXRange(
        tauValues, successRates, errorRates, effectiveCapacities
    );
    
    bchBaseXMax = baseXMax;
    bchFinalXMax = finalXMax;
    bchGraphXMax = finalXMax;
    
    // CALCULATE MIN/MAX POINTS within BASE RANGE ONLY (consistent with other graphs)
    let minSuccess = Infinity, maxSuccess = -Infinity;
    let minError = Infinity, maxError = -Infinity;
    let minCapacity = Infinity, maxCapacity = -Infinity;
    
    let minSuccessPoint = null, maxSuccessPoint = null;
    let minErrorPoint = null, maxErrorPoint = null;
    let minCapacityPoint = null, maxCapacityPoint = null;
    
    for (let i = 0; i < tauValues.length; i++) {
        const tau = tauValues[i];
        
        // Only consider points within BASE RANGE for min/max
        if (tau <= baseXMax) {
            const successRate = successRates[i];
            const errorRate = errorRates[i];
            const capacity = effectiveCapacities[i];
            
            // Track success rate min/max
            if (successRate < minSuccess) {
                minSuccess = successRate;
                minSuccessPoint = {
                    tau: tau,
                    value: successRate,
                    x: 50 + (tau / finalXMax) * 200,
                    y: 170 - (successRate / maxSuccessRate) * 120
                };
            }
            if (successRate > maxSuccess) {
                maxSuccess = successRate;
                maxSuccessPoint = {
                    tau: tau,
                    value: successRate,
                    x: 50 + (tau / finalXMax) * 200,
                    y: 170 - (successRate / maxSuccessRate) * 120
                };
            }
            
            // Track error rate min/max
            if (errorRate < minError) {
                minError = errorRate;
                minErrorPoint = {
                    tau: tau,
                    value: errorRate,
                    x: 50 + (tau / finalXMax) * 200,
                    y: 170 - (errorRate / maxErrorRate) * 120
                };
            }
            if (errorRate > maxError) {
                maxError = errorRate;
                maxErrorPoint = {
                    tau: tau,
                    value: errorRate,
                    x: 50 + (tau / finalXMax) * 200,
                    y: 170 - (errorRate / maxErrorRate) * 120
                };
            }
            
            // Track capacity min/max
            if (capacity < minCapacity) {
                minCapacity = capacity;
                minCapacityPoint = {
                    tau: tau,
                    value: capacity,
                    x: 50 + (tau / finalXMax) * 200,
                    y: 170 - (capacity / maxEffectiveCapacity) * 120
                };
            }
            if (capacity > maxCapacity) {
                maxCapacity = capacity;
                maxCapacityPoint = {
                    tau: tau,
                    value: capacity,
                    x: 50 + (tau / finalXMax) * 200,
                    y: 170 - (capacity / maxEffectiveCapacity) * 120
                };
            }
        }
    }
    
    // Store min/max points globally
    bchSuccessMinPoint = minSuccessPoint;
    bchSuccessMaxPoint = maxSuccessPoint;
    bchErrorMinPoint = minErrorPoint;
    bchErrorMaxPoint = maxErrorPoint;
    bchCapacityMinPoint = minCapacityPoint;
    bchCapacityMaxPoint = maxCapacityPoint;
    
    return { 
        tauValues, 
        successRates, 
        errorRates, 
        effectiveCapacities,
        maxSuccessRate: Math.max(maxSuccessRate, 0.1),
        maxErrorRate: Math.max(maxErrorRate, 0.1),
        maxEffectiveCapacity: Math.max(maxEffectiveCapacity, 0.1),
        maxTau: finalXMax,
        baseXMax,
        finalXMax,
        bchN,
        bchK,
        bchD,
        bchRate
    };
}


function calculateBCHSuccessProbability_JS(errorProb, erasureProb, bchN, bchD) {
    const pCorrect = 1 - errorProb - erasureProb;
    let successProb = 0;
    
    // CORRECTED: Sum over ALL possible errors (0 to n), not just correctable ones
    for (let e = 0; e <= bchN; e++) {
        // CORRECTED: For each e, sum erasures from 0 to (d-1-2e), but only if d-1-2e >= 0
        const maxErasures = bchD - 1 - 2 * e;
        
        if (maxErasures < 0) {
            // If d-1-2e < 0, then this error count e cannot be corrected with any erasures
            continue;
        }
        
        for (let s = 0; s <= maxErasures; s++) {
            // FIXED: Skip impossible erasure cases when erasureProb = 0
            if (erasureProb === 0 && s > 0) {
                continue; // Can't have s > 0 erasures when erasure probability is 0
            }
            
            // Check if we don't exceed the total codeword length
            if (e + s > bchN) continue;
            
            const remaining = bchN - e - s;
            if (remaining < 0) continue;
            
            const combinations = multinomialCoefficient(bchN, e, s, remaining);
            const prob = combinations * 
                       Math.pow(errorProb, e) * 
                       Math.pow(erasureProb, s) * 
                       Math.pow(pCorrect, remaining);
            successProb += prob;
        }
    }
    
    return Math.min(1, Math.max(0, successProb));
}

function convertBCHDataToSVGPoints(data, curveType) {
    if (data.tauValues.length === 0) return [];
    
    const points = [];
    const finalXMax = data.finalXMax || data.maxTau || 20; // Use dynamic range
    
    for (let i = 0; i < data.tauValues.length; i++) {
        const tau = data.tauValues[i];
        let yValue;
        
        switch (curveType) {
            case 'success':
                yValue = data.successRates[i];
                break;
            case 'error':
                yValue = data.errorRates[i];
                break;
            case 'capacity':
                yValue = data.effectiveCapacities[i];
                break;
            default:
                yValue = 0;
        }
        
        // Only include points within the final display range
        if (tau <= finalXMax) {
            // Convert to SVG coordinates using FINAL range for proper scaling
            const x = 50 + (tau / finalXMax) * 200;
            let y;
            
            // FIXED: Use appropriate max value for each curve type
            if (curveType === 'capacity') {
                y = 170 - (yValue / data.maxEffectiveCapacity) * 120;
            } else if (curveType === 'error') {
                y = 170 - (yValue / data.maxErrorRate) * 120;          // Use maxErrorRate for error curves
            } else { // success
                y = 170 - (yValue / data.maxSuccessRate) * 120;
            }
            
            points.push({ x, y, tau, value: yValue });
        }
    }
    
    return points;
}

function calculateBCHOperatingPoint(data) {
    if (data.tauValues.length === 0) return { success: null, error: null, capacity: null };
    
    const finalXMax = data.finalXMax || data.maxTau || 20; // Use dynamic range
    
    // Find the closest tau value to current threshold
    let closestIndex = 0;
    let minDiff = Math.abs(data.tauValues[0] - threshold);
    
    for (let i = 1; i < data.tauValues.length; i++) {
        const diff = Math.abs(data.tauValues[i] - threshold);
        if (diff < minDiff) {
            minDiff = diff;
            closestIndex = i;
        }
    }
    
    const tau = threshold;
    const successRate = data.successRates[closestIndex];
    const errorRate = data.errorRates[closestIndex];
    const effectiveCapacity = data.effectiveCapacities[closestIndex];
    
    return {
        success: {
            x: 50 + (tau / finalXMax) * 200, // Use dynamic scaling
            y: 170 - (successRate / data.maxSuccessRate) * 120,
            value: successRate
        },
        error: {
            x: 50 + (tau / finalXMax) * 200, // Use dynamic scaling
            y: 170 - (errorRate / data.maxErrorRate) * 120,           // FIXED: Use maxErrorRate
            value: errorRate
        },
        capacity: {
            x: 50 + (tau / finalXMax) * 200, // Use dynamic scaling
            y: 170 - (effectiveCapacity / data.maxEffectiveCapacity) * 120,
            value: effectiveCapacity
        }
    };
}

function plotBCHvsTau() {
    if (!showBCH) return;
    
    console.log('🚀 Generating BCH vs Tau plot...');
    
    const data = generateBCHvsTauData(sigma1, sigma2, amplitude1, amplitude2, bchM, bchT);
    
    if (data.tauValues.length === 0) {
        console.warn('No BCH data to plot - invalid parameters');
        return;
    }
    
    const traces = [
        {
            x: data.tauValues,
            y: data.successRates.map(rate => rate * 100), // Convert to percentage
            mode: 'lines',
            name: 'BCH Success Rate (%)',
            line: { color: '#00FF00', width: 3 },
            hovertemplate: 'τ=%{x}<br>Success Rate=%{y:.1f}%<extra></extra>'
        },
        {
            x: data.tauValues,
            y: data.errorRates.map(rate => rate * 100), // Convert to percentage
            mode: 'lines',
            name: 'BCH Error Rate (%)',
            line: { color: '#FF4444', width: 3 },
            hovertemplate: 'τ=%{x}<br>Error Rate=%{y:.1f}%<extra></extra>'
        },
        {
            x: data.tauValues,
            y: data.effectiveCapacities,
            mode: 'lines',
            name: 'Effective Capacity (bits/symbol)',
            line: { color: '#FFD700', width: 3 },
            yaxis: 'y2',
            hovertemplate: 'τ=%{x}<br>Effective Capacity=%{y:.3f}<extra></extra>'
        }
    ];
    
    // Add current operating point
    const currentBCHData = generateBCHvsTauData(sigma1, sigma2, amplitude1, amplitude2, bchM, bchT);
    const currentIndex = Math.round((threshold / 20) * currentBCHData.tauValues.length);
    if (currentIndex < currentBCHData.successRates.length) {
        traces.push({
            x: [threshold],
            y: [currentBCHData.successRates[currentIndex] * 100],
            mode: 'markers',
            name: 'Current Operating Point',
            marker: { color: '#FF6600', size: 10, symbol: 'circle' },
            hovertemplate: 'Current τ=%{x}<br>Success Rate=%{y:.1f}%<extra></extra>'
        });
    }
    
    const layout = {
        title: {
            text: `BCH(${Math.pow(2, bchM) - 1}, ${Math.max(0, Math.pow(2, bchM) - 1 - bchM * bchT)}) Performance vs Erasure Threshold`,
            font: { color: 'white', size: 16 }
        },
        xaxis: {
            title: { text: 'Erasure Threshold τ (tau)', font: { size: 14, color: 'white' } },
            gridcolor: 'rgba(255, 255, 255, 0.1)',
            zerolinecolor: 'rgba(255, 255, 255, 0.2)',
            tickfont: { color: 'white' }
        },
        yaxis: {
            title: { text: 'Success/Error Rate (%)', font: { size: 14, color: 'white' } },
            gridcolor: 'rgba(255, 255, 255, 0.1)',
            zerolinecolor: 'rgba(255, 255, 255, 0.2)',
            tickfont: { color: 'white' },
            range: [0, 100]
        },
        yaxis2: {
            title: { text: 'Effective Capacity (bits/symbol)', font: { size: 14, color: '#FFD700' } },
            overlaying: 'y',
            side: 'right',
            tickfont: { color: '#FFD700' },
            range: [0, Math.max(...data.effectiveCapacities) * 1.1]
        },
        showlegend: true,
        legend: {
            font: { color: 'white' },
            bgcolor: 'rgba(255, 255, 255, 0.1)',
            bordercolor: 'rgba(255, 255, 255, 0.2)',
            borderwidth: 1
        },
        paper_bgcolor: 'rgba(255, 255, 255, 0.05)',
        plot_bgcolor: 'rgba(255, 255, 255, 0.02)',
        font: { color: 'white' }
    };
    
    const config = {
        responsive: true,
        displayModeBar: true,
        toImageButtonOptions: {
            format: 'png',
            filename: 'bch_vs_tau',
            height: 600,
            width: 800,
            scale: 1
        }
    };
    
    // Create or update the plot
    let bchPlotDiv = document.getElementById('bch-tau-plot');
    if (!bchPlotDiv) {
        // Create the plot div if it doesn't exist
        bchPlotDiv = document.createElement('div');
        bchPlotDiv.id = 'bch-tau-plot';
        bchPlotDiv.style.height = '400px';
        bchPlotDiv.style.width = '100%';
        bchPlotDiv.style.marginTop = '20px';
        
        // Insert after the BCH performance summary
        const bchSection = document.querySelector('.bch-performance-summary');
        if (bchSection) {
            bchSection.parentNode.insertBefore(bchPlotDiv, bchSection.nextSibling);
        }
    }
    
    Plotly.newPlot(bchPlotDiv, traces, layout, config);
}

let bchPlotUpdateTimeout = null;

function debouncedBCHPlotUpdate() {
    if (bchPlotUpdateTimeout) {
        clearTimeout(bchPlotUpdateTimeout);
    }
    
    bchPlotUpdateTimeout = setTimeout(() => {
        if (showBCH) {
            plotBCHvsTau();
        }
    }, 100);
}
function calculateBCHPerformance() {
    if (bchK <= 0) {
        bchSuccessRate = 0;
        bchErrorRate = 1;
        bchEffectiveCapacity = 0;
        return;
    }

    const performance = calculateCurrentBCHPerformance(sigma1, sigma2, amplitude1, amplitude2, threshold, bchM, bchT);
    
    bchSuccessRate = performance.successRate;
    bchErrorRate = performance.errorRate;
    bchEffectiveCapacity = performance.effectiveCapacity;
}

function calculateCurrentBCHPerformance(sigma1, sigma2, amplitude1, amplitude2, threshold, bchM, bchT) {
    const window = {
        xStart: xStart,
        xEnd: xEnd
    };
    
    if (wasmReady) {
        console.log('🚀 Using WASM for current BCH performance calculation');
        
        try {
            const wasmResult = wasmCalculateBCHPerformance(
                sigma1, sigma2, amplitude1, amplitude2, threshold,
                bchM, bchT,
                window.xStart, window.xEnd
            );
            
            return {
                successRate: wasmResult.success_rate,
                errorRate: wasmResult.error_rate,
                effectiveCapacity: wasmResult.effective_capacity,
                bchN: wasmResult.bch_n,
                bchK: wasmResult.bch_k,
                bchD: wasmResult.bch_d,
                bchRate: wasmResult.bch_rate
            };
        } catch (error) {
            console.error('❌ WASM current BCH calculation failed:', error);
            return calculateCurrentBCHPerformance_JS(sigma1, sigma2, amplitude1, amplitude2, threshold, bchM, bchT);
        }
    } else {
        console.log('⚠️ Using JS fallback for current BCH performance calculation');
        return calculateCurrentBCHPerformance_JS(sigma1, sigma2, amplitude1, amplitude2, threshold, bchM, bchT);
    }
}


function calculateCurrentBCHPerformance_JS(sigma1, sigma2, amplitude1, amplitude2, threshold, bchM, bchT) {
    const window = {
        xStart: xStart,
        xEnd: xEnd
    };
    
    // Calculate BCH parameters
    const bchN = Math.pow(2, bchM) - 1;
    const bchK = Math.max(0, bchN - bchM * bchT);
    const bchD = 2 * bchT + 1;
    const bchRate = bchK > 0 ? bchK / bchN : 0;
    
    if (bchK <= 0) {
        return {
            successRate: 0,
            errorRate: 1,
            effectiveCapacity: 0,
            bchN,
            bchK,
            bchD,
            bchRate
        };
    }
    
    // Get channel performance at current threshold
    const result = calculateCapacityAtThreshold(sigma1, sigma2, amplitude1, amplitude2, threshold, window);
    const channelErrorProb = result.errorProbability;
    const channelErasureProb = result.erasureProbability;
    
    // Calculate BCH performance
    const successRate = calculateBCHSuccessProbability_JS(channelErrorProb, channelErasureProb, bchN, bchD);
    const errorRate = 1 - successRate;
    const effectiveCapacity = bchRate * successRate;
    
    return {
        successRate,
        errorRate,
        effectiveCapacity,
        bchN,
        bchK,
        bchD,
        bchRate
    };
}

function multinomialCoefficient(n, e, s, remaining) {
  if (e + s + remaining !== n || e < 0 || s < 0 || remaining < 0) return 0;
  
  // Use logarithmic calculation to prevent overflow
  let logResult = 0;
  
  // Calculate log(n!)
  for (let i = 1; i <= n; i++) {
    logResult += Math.log(i);
  }
  
  // Subtract log(e!)
  for (let i = 1; i <= e; i++) {
    logResult -= Math.log(i);
  }
  
  // Subtract log(s!)
  for (let i = 1; i <= s; i++) {
    logResult -= Math.log(i);
  }
  
  // Subtract log(remaining!)
  for (let i = 1; i <= remaining; i++) {
    logResult -= Math.log(i);
  }
  
  return Math.exp(logResult);
}

function debouncedBCHGraphUpdate() {
    if (bchGraphUpdateTimeout) {
        clearTimeout(bchGraphUpdateTimeout);
    }
    
    // FASTER timeout for more responsive updates
    bchGraphUpdateTimeout = setTimeout(() => {
        if (showBCH) {
            console.log('🚀 Updating BCH vs Tau graph with dynamic X-axis...');
            
            bchGraphData = generateBCHvsTauData(sigma1, sigma2, amplitude1, amplitude2, bchM, bchT);
            bchSuccessPoints = convertBCHDataToSVGPoints(bchGraphData, 'success');
            bchErrorPoints = convertBCHDataToSVGPoints(bchGraphData, 'error');
            bchCapacityPoints = convertBCHDataToSVGPoints(bchGraphData, 'capacity');
            bchOperatingPoints = calculateBCHOperatingPoint(bchGraphData);
            
            // FIXED: Force immediate min/max calculation - no need to wait for next cycle
            // The min/max points are already calculated inside generateBCHvsTauData
            console.log(`📊 BCH Graph: Base=${bchBaseXMax.toFixed(2)}, Display=${bchFinalXMax.toFixed(2)}, τ=${threshold.toFixed(2)}`);
            console.log(`🎯 BCH Min/Max points ready:`, {
                success: { min: bchSuccessMinPoint, max: bchSuccessMaxPoint },
                error: { min: bchErrorMinPoint, max: bchErrorMaxPoint },
                capacity: { min: bchCapacityMinPoint, max: bchCapacityMaxPoint }
            });
        }
    }, 50); // REDUCED: From 100ms to 50ms for faster response
}


function getBCHGraphColor(mode) {
    switch (mode) {
        case 'success':
            return '#00FF00'; // Green
        case 'error':
            return '#FF4444'; // Red
        case 'capacity':
            return '#FFD700'; // Gold
        default:
            return '#00FF00';
    }
}


function getCurrentBCHValue(mode) {
    const point = bchOperatingPoints[mode];
    return point ? point.value : 0;
}

// End BCH

function calculateSNRCapacity(sigma1, sigma2, amplitude1, amplitude2) {
    if (wasmReady) {
        try {
            return wasmCalculateSNRCapacity(sigma1, sigma2, amplitude1, amplitude2);
        } catch (error) {
            console.warn('⚠️ WASM SNR calculation failed, using JS fallback:', error);
        }
    }
    
    // JS fallback (your existing logic)
    let effectiveSigma;
    
    if (mode === 'baseline') {
        effectiveSigma = sigma1;
    } else {
        const totalAmplitude = amplitude1 + amplitude2;
        if (totalAmplitude > 0) {
            effectiveSigma = (amplitude1 * sigma1 + amplitude2 * sigma2) / totalAmplitude;
        } else {
            effectiveSigma = (sigma1 + sigma2) / 2;
        }
    }
    
    const snr = 1 / (effectiveSigma * effectiveSigma);
    return 0.5 * Math.log2(1 + snr);
}


function updateImpulsiveNoiseAnimation() {
    if (!impulsiveNoiseMode) return;
    
    // Update color phase for gradient rotation
    impulsiveNoiseParams.colorPhase += 0.02; // Adjust speed as needed
    if (impulsiveNoiseParams.colorPhase > 2 * Math.PI) {
        impulsiveNoiseParams.colorPhase = 0;
    }
    
    // Randomly update parameters every ~500ms (adjust frequency as needed)
    if (Math.random() < 0.01) { // ~1% chance per frame at 60fps ≈ every 1.67s
        impulsiveNoiseParams.sigma = 0.5 + Math.random() * 3.0; // Range: 0.5 to 3.5
        impulsiveNoiseParams.amplitude = 0.2 + Math.random() * 1.0; // Range: 0.2 to 1.2
        impulsiveNoiseParams.xOrigin = -8 + Math.random() * 16; // Range: -8 to 8
    }
    
    // Update the plot if in impulsive noise mode
    if (impulsiveNoiseMode) {
        updatePlot(); // Your existing plot update function
    }
    
    animationFrameId = requestAnimationFrame(updateImpulsiveNoiseAnimation);
}

// Function to generate color from gradient based on phase
function getImpulsiveNoiseColor(phase) {
    // Convert phase to 0-1 range for gradient interpolation
    const t = (Math.sin(phase) + 1) / 2;
    
    // Define gradient colors
    const color1 = { r: 65, g: 88, b: 208 };   // #4158D0
    const color2 = { r: 200, g: 80, b: 192 };  // #C850C0
    const color3 = { r: 255, g: 204, b: 112 }; // #FFCC70
    
    let r, g, b;
    
    if (t < 0.5) {
        // Interpolate between color1 and color2
        const localT = t * 2;
        r = Math.round(color1.r + (color2.r - color1.r) * localT);
        g = Math.round(color1.g + (color2.g - color1.g) * localT);
        b = Math.round(color1.b + (color2.b - color1.b) * localT);
    } else {
        // Interpolate between color2 and color3
        const localT = (t - 0.5) * 2;
        r = Math.round(color2.r + (color3.r - color2.r) * localT);
        g = Math.round(color2.g + (color3.g - color2.g) * localT);
        b = Math.round(color2.b + (color3.b - color2.b) * localT);
    }
    
    return `rgba(${r}, ${g}, ${b}, 0.5)`; // 30% opacity
}

// Function to generate impulsive noise Gaussian data
function generateImpulsiveNoiseData(xRange) {
    const { sigma, amplitude, xOrigin } = impulsiveNoiseParams;
    
    return xRange.map(x => {
        const exponent = -Math.pow(x - xOrigin, 2) / (2 * Math.pow(sigma, 2));
        return amplitude * Math.exp(exponent);
    });
}

function mapAlphaDisplayToTrue(aDisp){ 
  // TODO: choose real scaling; for now identity on [0,5]
  return aDisp; 
}

function epsU_clean(alpha, sigma, muPos, muNeg){
  // P(|X|>=α) averaged over s=±1 without impulses
  const uPos = (1 - Phi((alpha - muPos)/sigma)) + Phi((-alpha - muPos)/sigma);
  const uNeg = (1 - Phi((alpha - muNeg)/sigma)) + Phi((-alpha - muNeg)/sigma);
  return 0.5 * (uPos + uNeg);
}

// Optional: error restricted to τ<|X|<α for clean case (improves fidelity)
function p_clean_window(tau, alpha, sigma, muPos, muNeg){
  // For s=+1, error is X< -tau, but if α finite, exclude |X|>=α
  // Windowed wrong-sign mass is:
  const ePosLow = Phi((-tau - muPos)/sigma) - Phi((-alpha - muPos)/sigma); // (-α < X < -τ)
  const eNegHi  = (1 - Phi((tau - muNeg)/sigma)) - (1 - Phi((alpha - muNeg)/sigma)); // (τ < X < α)
  return 0.5 * (ePosLow + eNegHi);
}

const EPS = 1e-12;
function clamp01(x){ return Math.max(0, Math.min(1, x)); }
function clampProb(x){ return Math.max(EPS, Math.min(0.5, x)); }

// Impulsive Noise Capacity Graph Functions
function generateImpulsiveCapacityData(sigma1, sigma2, amplitude1, amplitude2, q, k) {
  const N = 50;
  const window = { xStart: xStart, xEnd: xEnd };

  // x-axis values and labels
  const xValues = [];
  let xAxisLabel = '';
  let maxXValue = 0;

  if (currentXAxis === 'tau') {
    const maxThreshold = 20;
    maxXValue = maxThreshold;
    for (let i = 0; i <= N; i++) xValues.push((i / N) * maxThreshold);
    xAxisLabel = 'τ (tau)';
  } else {
    // FIXED: Use the actual alpha slider range (0 to 20, same as tau)
    maxXValue = 20.0; // Changed from 5.0 to match the alpha slider range
    for (let i = 0; i <= N; i++) xValues.push((i / N) * 20.0);
    xAxisLabel = 'α (alpha)';
  }

  const capacitiesWithUpper = [];
  const capacitiesNoUpper   = [];

  let maxCapacityWithUpper = 0;
  let maxCapacityNoUpper   = 0;
  let lastRelevantX = 0;
  let previousWithUpper = null;
  let previousNoUpper   = null;
  const stabilityThreshold = 0.001;

  // Use the same σ your base uses internally
  const sigma = sigma1;

  // Means consistent with your base calculator:
  const muPos = (typeof amplitude2 === 'number' ? +amplitude2 : +1); // for s=+1
  const muNeg = (typeof amplitude1 === 'number' ? -amplitude1 : -1); // for s=-1

  // If sweeping α, precompute the α-independent no-upper capacity once at τ = threshold
  // NOW USES BERNOULLI-GAUSSIAN MODEL
  let C_noUpper_fixedTau = null;
  if (currentXAxis === 'alpha') {
    // Use BG model instead of mean-jitter
    C_noUpper_fixedTau = calculateCapacityBG_Wrapper(sigma, threshold, q, k, window.xStart, window.xEnd);
  }

  // Sweep x (either τ or α)
  for (let i = 0; i <= N; i++) {
    const xValue = xValues[i];

    let testTau, testQ = q;
    let alphaTrue = null;

    if (currentXAxis === 'tau') {
      testTau = xValue;
      // FIXED: Use the actual alpha slider value when sweeping tau
      alphaTrue = alphaThreshold; // Use the slider value directly
    } else {
      testTau = threshold; // τ fixed in α plot
      // FIXED: Use the swept alpha value directly (no mapping needed)
      alphaTrue = xValue; // This is the alpha we're sweeping
    }

    // Base clean terms at this τ (A=0)
    const result = calculateCapacityAtThreshold(sigma1, sigma2, amplitude1, amplitude2, testTau, window);
    const p_tau  = result?.errorProbability   ?? 0;
    const eL_tau = result?.erasureProbability ?? 0;

    // === WITH UPPER ===
    let capacityWithUpper;
    if (currentXAxis === 'tau') {
      // FIXED: Include upper erasures using the actual alpha slider value
      const eU_c = epsU_clean(alphaTrue, sigma, muPos, muNeg);
      const notErasedClean = Math.max(EPS, 1 - eL_tau - eU_c);

      // Clean wrong-sign mass within τ<|X|<α window
      const p_clean_win = p_clean_window(testTau, alphaTrue, sigma, muPos, muNeg);
      const condClean = clampProb(p_clean_win / notErasedClean);

      // Scale by (1-q) for large-impulse approximation
      capacityWithUpper = (1 - testQ) * notErasedClean * (1 - binaryEntropy(condClean));
    } else {
      // α sweep: include clean upper erasures explicitly
      const eU_c = epsU_clean(alphaTrue, sigma, muPos, muNeg);
      const notErasedClean = Math.max(EPS, 1 - eL_tau - eU_c);

      // Clean wrong-sign mass within τ<|X|<α window
      const p_clean_win = p_clean_window(testTau, alphaTrue, sigma, muPos, muNeg);
      const condClean = clampProb(p_clean_win / notErasedClean);

      // Scale by (1-q) for large-impulse approximation
      capacityWithUpper = (1 - testQ) * notErasedClean * (1 - binaryEntropy(condClean));
    }

    // === NO UPPER === NOW USES BERNOULLI-GAUSSIAN MODEL
    let capacityNoUpper;
    if (currentXAxis === 'tau') {
      // Use BG (Bernoulli-Gaussian) variance mixture instead of mean-jitter
      // σ₀ = sigma (quiet), σ₁ = k*sigma (impulsive), q = impulse probability
      capacityNoUpper = calculateCapacityBG_Wrapper(sigma, testTau, testQ, k, window.xStart, window.xEnd);
    } else {
      // α sweep: by definition no-upper is α-independent → flat line
      capacityNoUpper = C_noUpper_fixedTau;
    }

    capacitiesWithUpper.push(Math.max(0, capacityWithUpper));
    capacitiesNoUpper.push(Math.max(0, capacityNoUpper));

    maxCapacityWithUpper = Math.max(maxCapacityWithUpper, capacityWithUpper);
    maxCapacityNoUpper = Math.max(maxCapacityNoUpper, capacityNoUpper);

    if (previousWithUpper !== null && previousNoUpper !== null) {
      const changeWithUpper = Math.abs(capacityWithUpper - previousWithUpper);
      const changeNoUpper = Math.abs(capacityNoUpper - previousNoUpper);
      if (changeWithUpper > stabilityThreshold || changeNoUpper > stabilityThreshold) {
        lastRelevantX = xValue;
      }
    }
    previousWithUpper = capacityWithUpper;
    previousNoUpper = capacityNoUpper;
  }

  // X-axis domain
  let baseXMax, finalXMax;
  if (currentXAxis === 'tau') {
    baseXMax = Math.max(0.5, lastRelevantX * 1.1);
    if (threshold <= baseXMax) finalXMax = Math.max(baseXMax, 1.0);
    else finalXMax = threshold * 1.15;
    if (baseXMax < 1.0) finalXMax = Math.max(finalXMax, 1.5);
  } else {
    // FIXED: For alpha axis, use dynamic range based on alphaThreshold
    baseXMax = Math.max(0.5, lastRelevantX * 1.1);
    if (alphaThreshold <= baseXMax) finalXMax = Math.max(baseXMax, 1.0);
    else finalXMax = alphaThreshold * 1.15;
    if (baseXMax < 1.0) finalXMax = Math.max(finalXMax, 1.5);
  }

  impulsiveCapacityBaseXMax = baseXMax;
  impulsiveCapacityFinalXMax = finalXMax;
  impulsiveCapacityXMax = finalXMax;

  // Y-axis scale
  const maxCapacity = Math.max(maxCapacityWithUpper, maxCapacityNoUpper);
  impulsiveCapacityYMax = maxCapacity > 0 ? maxCapacity : 1;

  // Calculate min/max points within BASE RANGE ONLY
  let minCapacityWithUpper = Infinity, maxCapacityWithUpper_range = -Infinity;
  let minCapacityNoUpper = Infinity, maxCapacityNoUpper_range = -Infinity;
  let minPointWithUpper = null, maxPointWithUpper = null;
  let minPointNoUpper = null, maxPointNoUpper = null;

  for (let i = 0; i < xValues.length; i++) {
    const xValue = xValues[i];
    
    if (xValue <= baseXMax) {
      const capacityWithUpper = capacitiesWithUpper[i];
      const capacityNoUpper = capacitiesNoUpper[i];
      
      // Track min/max for "With Upper" curve
      if (capacityWithUpper < minCapacityWithUpper) {
        minCapacityWithUpper = capacityWithUpper;
        minPointWithUpper = {
          [currentXAxis]: xValue,
          capacity: capacityWithUpper,
          x: 50 + (xValue / finalXMax) * 200,
          y: 170 - (capacityWithUpper / impulsiveCapacityYMax) * 120
        };
      }
      if (capacityWithUpper > maxCapacityWithUpper_range) {
        maxCapacityWithUpper_range = capacityWithUpper;
        maxPointWithUpper = {
          [currentXAxis]: xValue,
          capacity: capacityWithUpper,
          x: 50 + (xValue / finalXMax) * 200,
          y: 170 - (capacityWithUpper / impulsiveCapacityYMax) * 120
        };
      }
      
      // Track min/max for "No Upper" curve
      if (capacityNoUpper < minCapacityNoUpper) {
        minCapacityNoUpper = capacityNoUpper;
        minPointNoUpper = {
          [currentXAxis]: xValue,
          capacity: capacityNoUpper,
          x: 50 + (xValue / finalXMax) * 200,
          y: 170 - (capacityNoUpper / impulsiveCapacityYMax) * 120
        };
      }
      if (capacityNoUpper > maxCapacityNoUpper_range) {
        maxCapacityNoUpper_range = capacityNoUpper;
        maxPointNoUpper = {
          [currentXAxis]: xValue,
          capacity: capacityNoUpper,
          x: 50 + (xValue / finalXMax) * 200,
          y: 170 - (capacityNoUpper / impulsiveCapacityYMax) * 120
        };
      }
    }
  }

  // Set the global min/max point variables based on the currently active mode
  if (impulsiveCapacityMode === 'with_upper') {
    impulsiveCapacityMinPoint = minPointWithUpper;
    impulsiveCapacityMaxPoint = maxPointWithUpper;
  } else {
    impulsiveCapacityMinPoint = minPointNoUpper;
    impulsiveCapacityMaxPoint = maxPointNoUpper;
  }

  const xTitle = (currentXAxis === 'tau') 
    ? 'τ (tau)'
    : 'α (alpha)';

  const graphTitle = (currentXAxis === 'tau')
    ? `Impulsive Channel Capacity vs τ \n (α = ${alphaThreshold.toFixed(1)})`
    : `Impulsive Channel Capacity vs α \n (τ = ${threshold.toFixed(1)})`;

  console.log(`📊 Impulsive Capacity: X-axis=${currentXAxis}, Base=${baseXMax.toFixed(2)}, Display=${finalXMax.toFixed(2)}, α=${alphaThreshold.toFixed(1)}, τ=${threshold.toFixed(1)}`);

  return {
    xValues,
    xAxisLabel: xTitle,
    graphTitle,
    capacitiesWithUpper,
    capacitiesNoUpper,
    maxCapacity: impulsiveCapacityYMax,
    baseXMax,
    finalXMax,
    currentXAxis
  };
}


function convertImpulsiveCapacityToSVGPoints(data, curveType) {
    const points = [];
    const finalXMax = impulsiveCapacityFinalXMax;
    const finalYMax = impulsiveCapacityYMax;
    
    const capacities = curveType === 'with_upper' ? data.capacitiesWithUpper : data.capacitiesNoUpper;
    
    // FIXED: Use xValues instead of tauValues
    for (let i = 0; i < data.xValues.length; i++) {
        const xValue = data.xValues[i];  // Changed from data.tauValues[i]
        const capacity = capacities[i];
        
        if (xValue <= finalXMax) {
            points.push({
                x: 50 + (xValue / finalXMax) * 200,
                y: 170 - (capacity / finalYMax) * 120,
                [data.currentXAxis === 'tau' ? 'tau' : 'alpha']: xValue,  // Dynamic key based on axis
                capacity: capacity
            });
        }
    }
    
    return points;
}

function calculateImpulsiveCapacityOperatingPoint() {
  const defaultPoint = { x: 50, y: 170, capacity: 0, capacityWithUpper: 0, capacityNoUpper: 0 };

  const currentTau = (typeof threshold === 'number' && isFinite(threshold)) ? threshold : 0;
  const currentAlpha = (typeof alphaThreshold === 'number' && isFinite(alphaThreshold)) ? alphaThreshold : 0;

  try {
    const window = { xStart: (xStart ?? -6), xEnd: (xEnd ?? 6) };

    // Base (A=0) terms
    const result = calculateCapacityAtThreshold(sigma1, sigma2, amplitude1, amplitude2, currentTau, window);
    if (!result) return defaultPoint;

    const p_tau = result.errorProbability ?? 0;
    const epsL_tau = result.erasureProbability ?? 0;

    const sigma = sigma1;
    const muPos = (typeof amplitude2 === 'number' ? +amplitude2 : +1);
    const muNeg = (typeof amplitude1 === 'number' ? -amplitude1 : -1);

    // === Policy 1: WITH UPPER ERASURES ===
    // FIXED: Use the actual alpha slider value
    const eU_c = epsU_clean(currentAlpha, sigma, muPos, muNeg);
    const notErasedClean = Math.max(1e-12, 1 - epsL_tau - eU_c);
    const p_clean_win = p_clean_window(currentTau, currentAlpha, sigma, muPos, muNeg);
    const condClean = clampProb(p_clean_win / notErasedClean);
    const capacityWithUpper = (1 - q) * notErasedClean * (1 - binaryEntropy(condClean));

    // === Policy 2: NO UPPER ERASURES ===
    const p_imp = p_impulse_no_upper_avg(currentTau, sigma, impulsiveK);
    const eL_imp = epsL_impulse_no_upper_avg(currentTau, sigma, impulsiveK);

    const p_no_upper = (1 - q) * p_tau + q * p_imp;
    const eL_no_upper = (1 - q) * epsL_tau + q * eL_imp;

    const denom2 = Math.max(1e-12, 1 - eL_no_upper);
    const capacityNoUpper = (1 - eL_no_upper) *
      (1 - binaryEntropy(Math.min(0.5, p_no_upper / denom2)));

    // Pick the active capacity for the operating point dot
    const currentCapacity = (impulsiveCapacityMode === 'with_upper')
      ? Math.max(0, capacityWithUpper)
      : Math.max(0, capacityNoUpper);

    // FIXED: Use the correct axis value for positioning
    const currentAxisValue = (currentXAxis === 'tau') ? currentTau : currentAlpha;
    
    // Axes scaling
    const xMax = (typeof impulsiveCapacityFinalXMax === 'number' && impulsiveCapacityFinalXMax > 0)
      ? impulsiveCapacityFinalXMax
      : (typeof impulsiveCapacityXMax === 'number' && impulsiveCapacityXMax > 0 ? impulsiveCapacityXMax : 20);

    const yMax = (typeof impulsiveCapacityYMax === 'number' && impulsiveCapacityYMax > 0)
      ? impulsiveCapacityYMax
      : 1;

    return {
      x: 50 + (currentAxisValue / xMax) * 200,
      y: 170 - (currentCapacity / yMax) * 120,
      capacity: currentCapacity || 0,
      capacityWithUpper: Math.max(0, capacityWithUpper) || 0,
      capacityNoUpper: Math.max(0, capacityNoUpper) || 0
    };
  } catch (error) {
    console.warn('Error calculating impulsive capacity operating point:', error);
    return defaultPoint;
  }
}



function debouncedImpulsiveCapacityUpdate() {
    if (impulsiveCapacityUpdateTimeout) {
        clearTimeout(impulsiveCapacityUpdateTimeout);
    }
    
    impulsiveCapacityUpdateTimeout = setTimeout(() => {
        if (showImpulsiveCapacityGraph && mode === 'impulsive') {
            console.log('🚀 Updating impulsive noise capacity graph...');
            
            const data = generateImpulsiveCapacityData(sigma1, sigma2, amplitude1, amplitude2, q, impulsiveK);
            
            // Create points for both curves
            const withUpperPoints = [];
            const noUpperPoints = [];
            
            for (let i = 0; i < data.xValues.length; i++) {
                const xValue = data.xValues[i];
                
                if (xValue <= data.finalXMax) {
                    // With upper curve point
                    withUpperPoints.push({
                        x: 50 + (xValue / data.finalXMax) * 200,
                        y: 170 - (data.capacitiesWithUpper[i] / data.maxCapacity) * 120,
                        [data.currentXAxis]: xValue,
                        capacity: data.capacitiesWithUpper[i]
                    });
                    
                    // No upper curve point
                    noUpperPoints.push({
                        x: 50 + (xValue / data.finalXMax) * 200,
                        y: 170 - (data.capacitiesNoUpper[i] / data.maxCapacity) * 120,
                        [data.currentXAxis]: xValue,
                        capacity: data.capacitiesNoUpper[i]
                    });
                }
            }
            
            impulsiveCapacityPoints = withUpperPoints;
            impulsiveCapacityNoUpperPoints = noUpperPoints;
            impulsiveCapacityOperatingPoint = calculateImpulsiveCapacityOperatingPoint();
            
            console.log(`📊 Impulsive Graph: Base=${impulsiveCapacityBaseXMax.toFixed(2)}, Display=${impulsiveCapacityFinalXMax.toFixed(2)}, τ=${threshold.toFixed(2)}`);
        }
    }, 50);
}

function getImpulsiveCapacityColor(mode) {
    switch (mode) {
        case 'with_upper':
            return '#00FF26'; // Green for with upper erasures
        case 'no_upper':
            return '#FF6600'; // Orange for no upper erasures
        default:
            return '#00FF26';
    }
}

function toggleXAxis() {
    const oldAxis = currentXAxis;
    if (currentXAxis === 'tau') {
        currentXAxis = 'alpha';
    } else {
        currentXAxis = 'tau';
    }
    
    console.log(`🔄 Switched from ${oldAxis} to ${currentXAxis}`);
    
    // Force immediate update
    if (showImpulsiveCapacityGraph && mode === 'impulsive') {
        // Force regeneration of graph data
        impulsiveGraphData = generateImpulsiveCapacityData(
            sigma1, sigma2, amplitude1, amplitude2, q, impulsiveK
        );
        
        // Then trigger the debounced update for the points
        debouncedImpulsiveCapacityUpdate();
    }
}

function validateAlphaThreshold(event) {
  const inputValue = parseFloat(event.target.value);
  
  // Allow empty input while typing
  if (event.target.value === '' || isNaN(inputValue)) {
    return;
  }
  
  const oldValue = alphaThreshold;
  // Alpha cannot be less than Tau.
  const newValue = Math.min(20, Math.max(threshold, inputValue)); 
  
  if (!isNaN(newValue)) {
    alphaThreshold = newValue;
    // This will eventually trigger the ImpBIEEC diagram update.
    // For now, let's just trigger a standard plot update.
    debouncedUpdatePlot(); 
  }
}


// Add this helper function inside your <script> tag.
function phi(z) {
  // Standard Normal Cumulative Distribution Function (CDF)
  return 0.5 * (1.0 + erf(z / Math.SQRT2));
}

// This is the main calculation logic.
function calculateImpulsiveBIEEC_JS(sigma, tau, alpha, q, k) {
  const impulse_a = k * sigma;

  // Helper function to calculate outcome probabilities for a given impulse 'a'
  function calculate_outcome_probs(a, sigma, tau, alpha) {
    // Probabilities for s = +1 (mean = 1.0 + a)
    const mu1 = 1.0 + a;
    const p_correct1 = phi((alpha - mu1) / sigma) - phi((tau - mu1) / sigma);
    const p_error1 = phi((-tau - mu1) / sigma) - phi((-alpha - mu1) / sigma);
    const eps_lower1 = phi((tau - mu1) / sigma) - phi((-tau - mu1) / sigma);
    const eps_upper1 = 1.0 - phi((alpha - mu1) / sigma) + phi((-alpha - mu1) / sigma);

    // Probabilities for s = -1 (mean = -1.0 + a)
    const mu2 = -1.0 + a;
    const p_correct2 = phi((-tau - mu2) / sigma) - phi((-alpha - mu2) / sigma);
    const p_error2 = phi((alpha - mu2) / sigma) - phi((tau - mu2) / sigma);
    const eps_lower2 = phi((tau - mu2) / sigma) - phi((-tau - mu2) / sigma);
    const eps_upper2 = 1.0 - phi((alpha - mu2) / sigma) + phi((-alpha - mu2) / sigma);

    // Average over s = +1 and s = -1
    return {
      pc: 0.5 * (p_correct1 + p_correct2),
      pe: 0.5 * (p_error1 + p_error2),
      eps_l: 0.5 * (eps_lower1 + eps_lower2),
      eps_u: 0.5 * (eps_upper1 + eps_upper2),
    };
  }

  // --- Calculate probabilities for the three channel states ---
  // State 1: Clean (A = 0)
  const clean_probs = calculate_outcome_probs(0.0, sigma, tau, alpha);
  
  // State 2: Positive Impulse (A = +k*sigma)
  const pos_imp_probs = calculate_outcome_probs(impulse_a, sigma, tau, alpha);

  // State 3: Negative Impulse (A = -k*sigma)
  const neg_imp_probs = calculate_outcome_probs(-impulse_a, sigma, tau, alpha);

  // --- Combine probabilities using q ---
  // Average the two impulsive states
  const pc_imp_avg = 0.5 * (pos_imp_probs.pc + neg_imp_probs.pc);
  const pe_imp_avg = 0.5 * (pos_imp_probs.pe + neg_imp_probs.pe);
  const eps_l_imp_avg = 0.5 * (pos_imp_probs.eps_l + neg_imp_probs.eps_l);
  const eps_u_imp_avg = 0.5 * (pos_imp_probs.eps_u + neg_imp_probs.eps_u);

  // Final weighted average
  return {
    pc_imp: (1.0 - q) * clean_probs.pc + q * pc_imp_avg,
    pe_imp: (1.0 - q) * clean_probs.pe + q * pe_imp_avg,
    eps_lower_imp: (1.0 - q) * clean_probs.eps_l + q * eps_l_imp_avg,
    eps_upper_imp: (1.0 - q) * clean_probs.eps_u + q * eps_u_imp_avg,
  };
}

function generate3DSurfaceData(sigma, q, k, policy) {
    const tauRange = { min: 0, max: 15, steps: 25 };
    const alphaRange = { min: 0, max: 15, steps: 25 };
    
    const tauValues = [];
    const alphaValues = [];
    const capacityMatrix = [];
    
    // Generate tau values
    for (let i = 0; i <= tauRange.steps; i++) {
        tauValues.push(tauRange.min + (tauRange.max - tauRange.min) * i / tauRange.steps);
    }
    
    // Generate alpha values
    for (let i = 0; i <= alphaRange.steps; i++) {
        alphaValues.push(alphaRange.min + (alphaRange.max - alphaRange.min) * i / alphaRange.steps);
    }
    
    // Generate capacity matrix
    for (let i = 0; i < alphaValues.length; i++) {
        const row = [];
        for (let j = 0; j < tauValues.length; j++) {
            const tau = tauValues[j];
            const alpha = alphaValues[i];
            
            // Ensure alpha >= tau for physical validity
            if (alpha >= tau) {
                const capacity = calculateImpulsiveCapacity3D(tau, alpha, sigma, q, k, policy);
                row.push(capacity);
            } else {
                row.push(null); // Invalid region
            }
        }
        capacityMatrix.push(row);
    }
    
    return {
        tauValues,
        alphaValues,
        capacityMatrix,
        maxCapacity: Math.max(...capacityMatrix.flat().filter(v => v !== null))
    };
}

function calculateImpulsiveCapacity3D(tau, alpha, sigma, q, k, policy) {
    const muPos = 1.0;  // amplitude2 equivalent
    const muNeg = -1.0; // -amplitude1 equivalent
    
    try {
        if (policy === 'with_upper') {
            // Policy 1: With upper erasures
            const window = { xStart: -20, xEnd: 20 }; // Define a reasonable integration window
            const basicPerf = calculateCapacityAtThreshold(sigma, sigma, 1.0, 1.0, tau, window);
            const p_tau = basicPerf.errorProbability;
            const eL_tau = basicPerf.erasureProbability;
            
            const eU_c = epsU_clean(alpha, sigma, muPos, muNeg);
            const notErasedClean = Math.max(1e-12, 1 - eL_tau - eU_c);
            const p_clean_win = p_clean_window(tau, alpha, sigma, muPos, muNeg);
            const condClean = clampProb(p_clean_win / notErasedClean);
            
            return Math.max(0, (1 - q) * notErasedClean * (1 - binaryEntropy(condClean)));
            
        } else {
            // Policy 2: No upper erasures
            const basicPerf = calculateBasicChannelPerformance3D(sigma, tau);
            const p_tau = basicPerf.errorProbability;
            const eL_tau = basicPerf.erasureProbability;
            
            const p_imp = p_impulse_no_upper_avg(tau, sigma, k);
            const eL_imp = epsL_impulse_no_upper_avg(tau, sigma, k);
            
            const p_no_upper = (1 - q) * p_tau + q * p_imp;
            const eL_no_upper = (1 - q) * eL_tau + q * eL_imp;
            
            const eL_clamped = clamp01(Math.min(1 - 1e-12, eL_no_upper));
            const denom = Math.max(1e-12, 1 - eL_clamped);
            const cond = clampProb(p_no_upper / denom);
            
            return Math.max(0, (1 - eL_clamped) * (1 - binaryEntropy(cond)));
        }
    } catch (error) {
        console.warn('Error in 3D capacity calculation:', error);
        return 0;
    }
}

function calculateBasicChannelPerformance3D(sigma, tau) {
    // This function was giving wrong baseline probabilities!
    // OLD (WRONG): const errorProb = 2 * (1 - Phi(tau / sigma + 1 / sigma));
    // OLD (WRONG): const erasureProb = 2 * Phi(tau / sigma) - 1;
    
    // FIXED: Use proper BPSK channel model for signals at ±1
    // For signal +1: P(error) = P(X < -tau) = Phi((-tau - 1)/sigma)
    // For signal -1: P(error) = P(X > +tau) = 1 - Phi((tau - (-1))/sigma) = 1 - Phi((tau + 1)/sigma)
    const errorProb_pos = Phi((-tau - 1) / sigma);  // +1 signal misclassified
    const errorProb_neg = 1 - Phi((tau + 1) / sigma);  // -1 signal misclassified
    const errorProb = 0.5 * (errorProb_pos + errorProb_neg);  // Average over both signals
    
    // For erasure: P(|X| ≤ tau) for each signal
    // For signal +1: P(-tau ≤ X ≤ tau) = Phi((tau - 1)/sigma) - Phi((-tau - 1)/sigma)
    // For signal -1: P(-tau ≤ X ≤ tau) = Phi((tau - (-1))/sigma) - Phi((-tau - (-1))/sigma)
    const erasureProb_pos = Phi((tau - 1) / sigma) - Phi((-tau - 1) / sigma);
    const erasureProb_neg = Phi((tau + 1) / sigma) - Phi((-tau + 1) / sigma);
    const erasureProb = 0.5 * (erasureProb_pos + erasureProb_neg);  // Average over both signals
    
    return {
        errorProbability: Math.max(0, Math.min(0.5, errorProb)),
        erasureProbability: Math.max(0, Math.min(1, erasureProb))
    };
}

function plot3DSurface(data, policy) {
    const colorscale = policy === 'with_upper' ? 
        [
            [0, '#002900'],      // Very dark green (from almost black)
            [0.25, '#006e10'],   // Dark green
            [0.5, '#00ff26'],    // Bright, vibrant green (similar to your active color)
            [0.75, '#98ff98'],   // Light, minty green
            [1, '#ffffff']       // White (unchanged)
        ]  :
        [
            [0, '#1a0000'],
            [0.25, '#660000'],
            [0.5, '#cc3300'],
            [0.75, '#ff6600'],
            [1, '#ffcc00']
        ];
    
    const surfaceTrace = {
        type: 'surface',
        x: data.tauValues,
        y: data.alphaValues,
        z: data.capacityMatrix,
        colorscale: colorscale,
        colorbar: {
            title: 'Capacity (bits/symbol)',
            titlefont: { color: 'white' },
            tickfont: { color: 'white' }
        },
        hovertemplate: 'τ: %{x:.2f}<br>α: %{y:.2f}<br>Capacity: %{z:.3f}<extra></extra>',
        showscale: true
    };
    
    const layout = {
        title: {
            text: `3D Surface: Impulsive Channel Capacity <br\> - ${policy === 'with_upper' ? 'With Upper Erasures' : 'No Upper Erasures'}`,
            font: { color: 'white', size: 16 }
        },
        scene: {
            xaxis: {
                // CORRECTED STRUCTURE
                title: {
                    text: 'τ',
                    font: { color: 'white' }
                },
                tickfont: { color: 'white' },
                gridcolor: 'rgba(255, 255, 255, 0.3)',
                zerolinecolor: 'rgba(255, 255, 255, 0.5)'
            },
            yaxis: {
                // CORRECTED STRUCTURE
                title: {
                    text: 'α',
                    font: { color: 'white' }
                },
                tickfont: { color: 'white' },
                gridcolor: 'rgba(255, 255, 255, 0.3)',
                zerolinecolor: 'rgba(255, 255, 255, 0.5)'
            },
            zaxis: {
                // CORRECTED STRUCTURE
                title: {
                    text: 'Capacity',
                    font: { color: 'white' }
                },
                tickfont: { color: 'white' },
                gridcolor: 'rgba(255, 255, 255, 0.3)',
                zerolinecolor: 'rgba(255, 255, 255, 0.5)'
            },
            bgcolor: 'rgba(0, 0, 0, 0)',
            camera: {
                eye: { x: 0, y: 1.8, z: 1.8 }
            }
        },
        paper_bgcolor: 'rgba(0, 0, 0, 0)',
        plot_bgcolor: 'rgba(0, 0, 0, 0)',
        font: { color: 'white' }
    };
    
    const config = {
        responsive: true,
        displayModeBar: true,
        toImageButtonOptions: {
            format: 'png',
            filename: `impulsive_capacity_3d_${policy}`,
            height: 100,
            width: 100,
            scale: 1
        }
    };
    
    let plotDiv = document.getElementById('impulsive-3d-plot');
    if (plotDiv) {
        Plotly.newPlot(plotDiv, [surfaceTrace], layout, config);
    }
}

function plot2DHeatmap(data, policy) {
    const colorscale = policy === 'with_upper' ? 
        [
            [0, '#002900'],      // Very dark green (from almost black)
            [0.25, '#006e10'],   // Dark green
            [0.5, '#00ff26'],    // Bright, vibrant green (similar to your active color)
            [0.75, '#98ff98'],   // Light, minty green
            [1, '#ffffff']       // White (unchanged)
        ] :
        [
            [0, '#1a0000'],
            [0.25, '#660000'],
            [0.5, '#cc3300'],
            [0.75, '#ff6600'],
            [1, '#ffcc00']
        ];
    
    const heatmapTrace = {
        type: 'heatmap',
        x: data.tauValues,
        y: data.alphaValues,
        z: data.capacityMatrix,
        colorscale: colorscale,
        colorbar: {
            title: 'Capacity (bits/symbol)',
            titlefont: { color: 'white' },
            tickfont: { color: 'white' }
        },
        hoverongaps: false,
        hovertemplate: 'τ: %{x:.2f}<br>α: %{y:.2f}<br>Capacity: %{z:.4f}<extra></extra>'
    };
    
    const layout = {
        title: {
            text: `2D Heatmap: Impulsive Channel Capacity <br\> - ${policy === 'with_upper' ? 'With Upper Erasures' : 'No Upper Erasures'}`,
            font: { color: 'white', size: 16 }
        },
        xaxis: {
            // CORRECTED STRUCTURE
            title: {
                text: 'τ (tau) - Lower Erasure Threshold',
                font: { color: 'white' }
            },
            tickfont: { color: 'white' },
            gridcolor: 'rgba(255, 255, 255, 0.3)',
            zerolinecolor: 'rgba(255, 255, 255, 0.5)'
        },
        yaxis: {
            // CORRECTED STRUCTURE
            title: {
                text: 'α (alpha) - Upper Erasure Threshold',
                font: { color: 'white' }
            },
            tickfont: { color: 'white' },
            gridcolor: 'rgba(255, 255, 255, 0.3)',
            zerolinecolor: 'rgba(255, 255, 255, 0.5)'
        },
        paper_bgcolor: 'rgba(0, 0, 0, 0)',
        plot_bgcolor: 'rgba(0, 0, 0, 0)',
        font: { color: 'white' }
    };
    
    const config = {
        responsive: true,
        displayModeBar: true,
        toImageButtonOptions: {
            format: 'png',
            filename: `impulsive_capacity_heatmap_${policy}`,
            height: 100,
            width: 100,
            scale: 1
        }
    };
    
    let plotDiv = document.getElementById('impulsive-3d-plot');
    if (plotDiv) {
        Plotly.newPlot(plotDiv, [heatmapTrace], layout, config);
    }
}

function debouncedImpulsive3dUpdate() {
    if (impulsive3dUpdateTimeout) {
        clearTimeout(impulsive3dUpdateTimeout);
    }
    
    impulsive3dUpdateTimeout = setTimeout(() => {
        if (showImpulsive3d && mode === 'impulsive') {
            console.log('🚀 Updating 3D impulsive noise visualization...');
            
            impulsive3dData = generate3DSurfaceData(sigma1, q, impulsiveK, impulsive3dPolicy);
            
            if (show3dSurface && !show2dHeatmap) {
                plot3DSurface(impulsive3dData, impulsive3dPolicy);
            } else if (show2dHeatmap && !show3dSurface) {
                plot2DHeatmap(impulsive3dData, impulsive3dPolicy);
            } else if (show3dSurface) {
                // Default to 3D if both are selected
                plot3DSurface(impulsive3dData, impulsive3dPolicy);
            }
        }
    }, 100);
}


function handle3dViewToggle() {
    if (!show3dSurface) {
        show3dSurface = true;
        show2dHeatmap = false;
        if (showImpulsive3d && mode === 'impulsive') {
            debouncedImpulsive3dUpdate();
        }
    }
}

/**
 * Sets the visualization to 2D Heatmap.
 */
function handle2dViewToggle() {
    if (!show2dHeatmap) {
        show3dSurface = false;
        show2dHeatmap = true;
        if (showImpulsive3d && mode === 'impulsive') {
            debouncedImpulsive3dUpdate();
        }
    }
}

// ============================================================================
// BEGIN IMPULSIVE BCH PARAMETER MANAGEMENT
// ============================================================================

function updateImpulsiveBCHParameters() {
  impulsiveBchN = Math.pow(2, impulsiveBchM) - 1;
  impulsiveBchK = Math.max(0, impulsiveBchN - impulsiveBchM * impulsiveBchT);
  impulsiveBchD = 2 * impulsiveBchT + 1;
  impulsiveBchRate = impulsiveBchK > 0 ? impulsiveBchK / impulsiveBchN : 0;
  
  if (showImpulsiveBCH) {
    calculateImpulsiveBCHPerformance();
  }
}

function updateImpulsiveBCHParametersWithGraph() {
    updateImpulsiveBCHParameters();
    if (showImpulsiveBCH) {
        debouncedImpulsiveBCHGraphUpdate();
    }
}

function validateImpulsiveBCHM(event) {
  const newValue = Math.min(10, Math.max(1, parseInt(event.target.value) || 4));
  if (newValue !== impulsiveBchM) {
    impulsiveBchM = newValue;
    updateImpulsiveBCHParametersWithGraph();
  }
}

function validateImpulsiveBCHT(event) {
  const newValue = Math.min(20, Math.max(0, parseInt(event.target.value) || 2));
  if (newValue !== impulsiveBchT) {
    impulsiveBchT = newValue;
    updateImpulsiveBCHParametersWithGraph();
  }
}

// ============================================================================
// IMPULSIVE BCH PERFORMANCE CALCULATION
// ============================================================================

function calculateImpulsiveBCHPerformance() {
    if (impulsiveBchK <= 0) {
        impulsiveBchSuccessRate = 0;
        impulsiveBchErrorRate = 1;
        impulsiveBchEffectiveCapacity = 0;
        return;
    }

    const performance = calculateCurrentImpulsiveBCHPerformance(
        sigma1, sigma2, amplitude1, amplitude2, threshold, alphaThreshold, 
        q, impulsiveK, impulsiveBchM, impulsiveBchT, impulsiveBchPolicy
    );
    
    impulsiveBchSuccessRate = performance.successRate;
    impulsiveBchErrorRate = performance.errorRate;
    impulsiveBchEffectiveCapacity = performance.effectiveCapacity;
}

function calculateCurrentImpulsiveBCHPerformance(
  sigma1, /*unused sigma2*/ _sigma2, /*unused amp1*/ _amplitude1, /*unused amp2*/ _amplitude2,
  tau, alpha, q, k, bchM, bchT, policy
) {
  // BCH params
  const bchN = Math.pow(2, bchM) - 1;
  const bchK = Math.max(0, bchN - bchM * bchT);
  const bchD = 2 * bchT + 1;
  const bchRate = bchK > 0 ? bchK / bchN : 0;

  if (bchK <= 0) {
    return { successRate: 0, errorRate: 1, effectiveCapacity: 0, bchN, bchK, bchD, bchRate };
  }

  // IMPORTANT: disable alpha when policy === 'no_upper'
  const ALPHA_OFF = 1e9;
  const alphaForCalc = (policy === 'with_upper') ? alpha : ALPHA_OFF;

  // Single-σ mode (σ1=σ2=σ; amplitudes fixed to 1)
  const channelPerf = calculateImpulsiveChannelPerformance(sigma1, tau, alphaForCalc, q, k, policy);

  const successRate = calculateImpulsiveBCHSuccessProbability(
    channelPerf.errorProbability,
    channelPerf.erasureProbability,
    bchN, bchD
  );
  const errorRate = 1 - successRate;
  const effectiveCapacity = bchRate * successRate;

  return { successRate, errorRate, effectiveCapacity, bchN, bchK, bchD, bchRate };
}

function calculateImpulsiveChannelPerformance(sigma, tau, alpha, q, k, policy) {
  try {
    // Disable upper erasures by sending an effectively-infinite alpha to the model
    const ALPHA_OFF = 1e9; // large enough that |X| >= alpha never happens numerically
    const alphaForCalc = (policy === 'with_upper') ? alpha : ALPHA_OFF;

    // Your model: amplitudes fixed to 1, σ1 = σ2 = sigma in this mode
    const res = calculateImpulsiveBIEEC_JS(sigma, tau, alphaForCalc, q, k);

    // Raw outputs
    let pe      = res.pe_imp;
    const epsL  = res.eps_lower_imp;
    const epsU  = res.eps_upper_imp;

    // Combine erasures per policy (with alpha disabled above, epsU≈0 in no_upper)
    let eps = (policy === 'with_upper') ? (epsL + epsU) : epsL;

    // Clamp and renormalize so pe + eps + pc = 1 exactly
    const clamp01 = (x) => Math.max(0, Math.min(1, x));
    pe  = clamp01(pe);
    eps = clamp01(eps);
    let pc = 1 - pe - eps;

    if (pc < 0) {
      const deficit = -pc;
      const trimEps = Math.min(deficit, eps);
      eps -= trimEps;
      pc = 1 - pe - eps;
      if (pc < 0) {
        const trimPe = Math.min(-pc, pe);
        pe -= trimPe;
        pc = 1 - pe - eps;
      }
    }

    return {
      errorProbability: clamp01(pe),
      erasureProbability: clamp01(eps),
      correctProbability: clamp01(pc)
    };
  } catch (error) {
    console.warn('Error calculating impulsive channel performance:', error);
    return { errorProbability: 0.5, erasureProbability: 0, correctProbability: 0.5 };
  }
}


function calculateImpulsiveBCHSuccessProbability(errorProb, erasureProb, bchN, bchD) {
    // Clamp probabilities for safety
    const p = Math.max(0.0, Math.min(1.0, errorProb));
    const e = Math.max(0.0, Math.min(1.0 - p, erasureProb));
    const c = 1.0 - p - e;
    
    let logSum = Number.NEGATIVE_INFINITY;
    
    // CORRECTED: Sum over ALL possible errors (0 to n), not just correctable ones
    for (let err = 0; err <= bchN; err++) {
        // CORRECTED: For each e, sum erasures from 0 to (d-1-2e), but only if d-1-2e >= 0
        const maxSByD = Math.max(-1, bchD - 1 - 2 * err);
        if (maxSByD < 0) {
            continue;
        }
        const maxSLen = bchN - err;
        const maxS = Math.min(maxSByD, maxSLen);
        
        for (let era = 0; era <= maxS; era++) {
            const rem = bchN - err - era;
            
            // Calculate log multinomial coefficient
            const logComb = logMultinomialCoefficient(bchN, err, era, rem);
            if (!isFinite(logComb)) {
                continue;
            }
            
            // FIXED: Calculate log probability mass with safe handling of 0^0
            const lp = safeLogPow(p, err) + safeLogPow(e, era) + safeLogPow(c, rem);
            
            if (!isFinite(lp)) {
                // This term is exactly zero; skip in log-sum
                continue;
            }
            
            // Log-sum-exp accumulate with improved numerical stability
            if (logSum === Number.NEGATIVE_INFINITY) {
                logSum = logComb + lp;
            } else {
                const a = logSum;
                const b = logComb + lp;
                const m = Math.max(a, b);
                logSum = m + Math.log(Math.exp(a - m) + Math.exp(b - m));
            }
        }
    }
    
    if (logSum === Number.NEGATIVE_INFINITY) {
        return 0.0;
    } else {
        return Math.max(0.0, Math.min(1.0, Math.exp(logSum)));
    }
}

// ============================================================================
// IMPULSIVE BCH vs TAU GRAPH GENERATION
// ============================================================================

function generateImpulsiveBCHvsTauData(
  sigma1, /*unused sigma2*/ _sigma2, /*unused amp1*/ _amplitude1, /*unused amp2*/ _amplitude2,
  q, k, bchM, bchT, policy
) {
  const N = 50;
  const maxThreshold = 20;

  const tauValues = [];
  const successRates = [];
  const errorRates = [];
  const effectiveCapacities = [];

  // BCH
  const bchN = Math.pow(2, bchM) - 1;
  const bchK = Math.max(0, bchN - bchM * bchT);
  const bchD = 2 * bchT + 1;
  const bchRate = bchK > 0 ? bchK / bchN : 0;

  if (bchK <= 0) {
    impulsiveBchSuccessMinPoint = impulsiveBchSuccessMaxPoint =
    impulsiveBchErrorMinPoint   = impulsiveBchErrorMaxPoint   =
    impulsiveBchCapacityMinPoint= impulsiveBchCapacityMaxPoint= null;

    return {
      tauValues: [], successRates: [], errorRates: [], effectiveCapacities: [],
      maxSuccessRate: 1, maxErrorRate: 1, maxEffectiveCapacity: 1,
      maxTau: 20, baseXMax: 20, finalXMax: 20, bchN, bchK, bchD, bchRate
    };
  }

  // Disable alpha when policy === 'no_upper'
  const ALPHA_OFF = 1e9;
  const alphaForCalc = (policy === 'with_upper') ? alphaThreshold : ALPHA_OFF;

  let maxSuccessRate = 0;
  let maxErrorRate = 0;
  let maxEffectiveCapacity = 0;

  for (let i = 0; i <= N; i++) {
    const tau = (i / N) * maxThreshold;
    tauValues.push(tau);

    const channelPerf = calculateImpulsiveChannelPerformance(
      sigma1,               // single-σ mode
      tau,
      alphaForCalc,         // neutralized when no_upper
      q, k, policy
    );

    const success = calculateImpulsiveBCHSuccessProbability(
      channelPerf.errorProbability,
      channelPerf.erasureProbability,
      bchN, bchD
    );
    const err = 1 - success;
    const cap = bchRate * success;

    successRates.push(success);
    errorRates.push(err);
    effectiveCapacities.push(cap);

    if (success > maxSuccessRate) maxSuccessRate = success;
    if (err     > maxErrorRate)  maxErrorRate   = err;
    if (cap     > maxEffectiveCapacity) maxEffectiveCapacity = cap;
  }

  const { baseXMax, finalXMax } = calculateImpulsiveBCHDynamicXRange(
    tauValues, successRates, errorRates, effectiveCapacities
  );

  impulsiveBchBaseXMax = baseXMax;
  impulsiveBchFinalXMax = finalXMax;
  impulsiveBchGraphXMax = finalXMax;

  // Min/max points within BASE range
  let minSuccess = Infinity, maxSuccess = -Infinity;
  let minError = Infinity, maxError = -Infinity;
  let minCapacity = Infinity, maxCapacity = -Infinity;

  let minSuccessPoint = null, maxSuccessPoint = null;
  let minErrorPoint = null, maxErrorPoint = null;
  let minCapacityPoint = null, maxCapacityPoint = null;

  for (let i = 0; i < tauValues.length; i++) {
    const tau = tauValues[i];
    if (tau > baseXMax) continue;

    const s = successRates[i];
    const e = errorRates[i];
    const c = effectiveCapacities[i];

    if (s < minSuccess) { minSuccess = s; minSuccessPoint = { tau, value: s, x: 50 + (tau / finalXMax) * 200, y: 170 - (s / maxSuccessRate) * 120 }; }
    if (s > maxSuccess) { maxSuccess = s; maxSuccessPoint = { tau, value: s, x: 50 + (tau / finalXMax) * 200, y: 170 - (s / maxSuccessRate) * 120 }; }

    if (e < minError)   { minError   = e; minErrorPoint   = { tau, value: e, x: 50 + (tau / finalXMax) * 200, y: 170 - (e / maxErrorRate) * 120   }; }
    if (e > maxError)   { maxError   = e; maxErrorPoint   = { tau, value: e, x: 50 + (tau / finalXMax) * 200, y: 170 - (e / maxErrorRate) * 120   }; }

    if (c < minCapacity){ minCapacity= c; minCapacityPoint= { tau, value: c, x: 50 + (tau / finalXMax) * 200, y: 170 - (c / maxEffectiveCapacity) * 120 }; }
    if (c > maxCapacity){ maxCapacity= c; maxCapacityPoint= { tau, value: c, x: 50 + (tau / finalXMax) * 200, y: 170 - (c / maxEffectiveCapacity) * 120 }; }
  }

  impulsiveBchSuccessMinPoint  = minSuccessPoint;
  impulsiveBchSuccessMaxPoint  = maxSuccessPoint;
  impulsiveBchErrorMinPoint    = minErrorPoint;
  impulsiveBchErrorMaxPoint    = maxErrorPoint;
  impulsiveBchCapacityMinPoint = minCapacityPoint;
  impulsiveBchCapacityMaxPoint = maxCapacityPoint;

  return {
    tauValues, successRates, errorRates, effectiveCapacities,
    maxSuccessRate: Math.max(maxSuccessRate, 0.1),
    maxErrorRate: Math.max(maxErrorRate, 0.1),
    maxEffectiveCapacity: Math.max(maxEffectiveCapacity, 0.1),
    maxTau: finalXMax, baseXMax, finalXMax,
    bchN, bchK, bchD, bchRate
  };
}

function calculateImpulsiveBCHDynamicXRange(tauValues, successRates, errorRates, effectiveCapacities) {
    let lastRelevantTau = 0;
    let previousSuccessRate = null;
    let previousErrorRate = null;
    let previousCapacity = null;
    const stabilityThreshold = 0.001;
    
    let optimalPerformanceThreshold = 0.95;
    let firstOptimalTau = Infinity;
    
    for (let i = 0; i < tauValues.length; i++) {
        const currentTau = tauValues[i];
        const currentSuccess = successRates[i];
        const currentError = errorRates[i];
        const currentCapacity = effectiveCapacities[i];
        
        if (currentSuccess > optimalPerformanceThreshold && firstOptimalTau === Infinity) {
            firstOptimalTau = currentTau;
        }
        
        if (previousSuccessRate !== null) {
            const successChange = Math.abs(currentSuccess - previousSuccessRate);
            const errorChange = Math.abs(currentError - previousErrorRate);
            const capacityChange = Math.abs(currentCapacity - previousCapacity);
            
            if (successChange > stabilityThreshold || 
                errorChange > stabilityThreshold || 
                capacityChange > stabilityThreshold) {
                lastRelevantTau = currentTau;
            }
        }
        
        previousSuccessRate = currentSuccess;
        previousErrorRate = currentError;
        previousCapacity = currentCapacity;
    }
    
    const algorithmicRelevantTau = Math.min(lastRelevantTau, firstOptimalTau);
    const baseXMax = Math.max(0.5, algorithmicRelevantTau * 1.1);
    
    const maxSuccessRate = Math.max(...successRates);
    let rangeShrinkFactor = 1.0;
    
    if (maxSuccessRate > 0.99) {
        rangeShrinkFactor = 0.6;
    } else if (maxSuccessRate > 0.95) {
        rangeShrinkFactor = 0.8;
    }
    
    const adjustedBaseXMax = Math.max(0.5, baseXMax * rangeShrinkFactor);
    
    let finalXMax;
    if (threshold <= adjustedBaseXMax) {
        finalXMax = Math.max(adjustedBaseXMax, 1.0);
    } else {
        finalXMax = threshold * 1.15;
    }
    
    if (adjustedBaseXMax < 1.0) {
        finalXMax = Math.max(finalXMax, 1.5);
    }
    
    finalXMax = Math.max(finalXMax, adjustedBaseXMax);
    
    console.log(`📊 Impulsive BCH X-axis: Base=${adjustedBaseXMax.toFixed(2)}, Final=${finalXMax.toFixed(2)}, τ=${threshold.toFixed(2)}, MaxSuccess=${maxSuccessRate.toFixed(3)}`);
    
    return { baseXMax: adjustedBaseXMax, finalXMax };
}

// ============================================================================
// IMPULSIVE BCH SVG CONVERSION AND OPERATING POINT
// ============================================================================

function convertImpulsiveBCHDataToSVGPoints(data, curveType) {
    if (data.tauValues.length === 0) return [];
    
    const points = [];
    const finalXMax = data.finalXMax || data.maxTau || 20;
    
    for (let i = 0; i < data.tauValues.length; i++) {
        const tau = data.tauValues[i];
        let yValue;
        
        switch (curveType) {
            case 'success':
                yValue = data.successRates[i];
                break;
            case 'error':
                yValue = data.errorRates[i];
                break;
            case 'capacity':
                yValue = data.effectiveCapacities[i];
                break;
            default:
                yValue = 0;
        }
        
        if (tau <= finalXMax) {
            const x = 50 + (tau / finalXMax) * 200;
            let y;
            
            if (curveType === 'capacity') {
                y = 170 - (yValue / data.maxEffectiveCapacity) * 120;
            } else if (curveType === 'error') {
                y = 170 - (yValue / data.maxErrorRate) * 120;
            } else {
                y = 170 - (yValue / data.maxSuccessRate) * 120;
            }
            
            points.push({ x, y, tau, value: yValue });
        }
    }
    
    return points;
}

function calculateImpulsiveBCHOperatingPoint(data) {
    if (data.tauValues.length === 0) return { success: null, error: null, capacity: null };
    
    const finalXMax = data.finalXMax || data.maxTau || 20;
    
    let closestIndex = 0;
    let minDiff = Math.abs(data.tauValues[0] - threshold);
    
    for (let i = 1; i < data.tauValues.length; i++) {
        const diff = Math.abs(data.tauValues[i] - threshold);
        if (diff < minDiff) {
            minDiff = diff;
            closestIndex = i;
        }
    }
    
    const tau = threshold;
    const successRate = data.successRates[closestIndex];
    const errorRate = data.errorRates[closestIndex];
    const effectiveCapacity = data.effectiveCapacities[closestIndex];
    
    return {
        success: {
            x: 50 + (tau / finalXMax) * 200,
            y: 170 - (successRate / data.maxSuccessRate) * 120,
            value: successRate
        },
        error: {
            x: 50 + (tau / finalXMax) * 200,
            y: 170 - (errorRate / data.maxErrorRate) * 120,
            value: errorRate
        },
        capacity: {
            x: 50 + (tau / finalXMax) * 200,
            y: 170 - (effectiveCapacity / data.maxEffectiveCapacity) * 120,
            value: effectiveCapacity
        }
    };
}

// ============================================================================
// IMPULSIVE BCH HELPER FUNCTIONS
// ============================================================================

function debouncedImpulsiveBCHGraphUpdate() {
    if (impulsiveBchGraphUpdateTimeout) {
        clearTimeout(impulsiveBchGraphUpdateTimeout);
    }
    
    impulsiveBchGraphUpdateTimeout = setTimeout(() => {
        if (showImpulsiveBCH) {
            console.log('🚀 Updating Impulsive BCH vs Tau graph...');
            
            impulsiveBchGraphData = generateImpulsiveBCHvsTauData(
                sigma1, sigma2, amplitude1, amplitude2, q, impulsiveK, 
                impulsiveBchM, impulsiveBchT, impulsiveBchPolicy
            );
            impulsiveBchSuccessPoints = convertImpulsiveBCHDataToSVGPoints(impulsiveBchGraphData, 'success');
            impulsiveBchErrorPoints = convertImpulsiveBCHDataToSVGPoints(impulsiveBchGraphData, 'error');
            impulsiveBchCapacityPoints = convertImpulsiveBCHDataToSVGPoints(impulsiveBchGraphData, 'capacity');
            impulsiveBchOperatingPoints = calculateImpulsiveBCHOperatingPoint(impulsiveBchGraphData);
            
            console.log(`📊 Impulsive BCH Graph: Base=${impulsiveBchBaseXMax.toFixed(2)}, Display=${impulsiveBchFinalXMax.toFixed(2)}, τ=${threshold.toFixed(2)}`);
        }
    }, 50);
}

function getImpulsiveBCHGraphColor(mode) {
    switch (mode) {
        case 'success':
            return '#00FF26'; // Bright Green
        case 'error':
            return '#FF4444'; // Red
        case 'capacity':
            return '#FF6600'; // Orange
        default:
            return '#00FF26';
    }
}

function getImpulsiveBCHMinMaxPoints(mode) {
    let rawMinPoint, rawMaxPoint;
    
    // Get the raw data points (tau, value) without SVG coordinates
    switch (mode) {
        case 'success':
            rawMinPoint = impulsiveBchSuccessMinPoint;
            rawMaxPoint = impulsiveBchSuccessMaxPoint;
            break;
        case 'error':
            rawMinPoint = impulsiveBchErrorMinPoint;
            rawMaxPoint = impulsiveBchErrorMaxPoint;
            break;
        case 'capacity':
            rawMinPoint = impulsiveBchCapacityMinPoint;
            rawMaxPoint = impulsiveBchCapacityMaxPoint;
            break;
        default:
            return { min: null, max: null };
    }
    
    if (!rawMinPoint || !rawMaxPoint) {
        return { min: null, max: null };
    }
    
    // Get current scaling factors
    const currentXMax = impulsiveBchGraphXMax || impulsiveBchFinalXMax || 20;
    let currentYMax;
    
    switch (mode) {
        case 'success':
            currentYMax = impulsiveBchGraphData.maxSuccessRate || 1;
            break;
        case 'error':
            currentYMax = impulsiveBchGraphData.maxErrorRate || 1;
            break;
        case 'capacity':
            currentYMax = impulsiveBchGraphData.maxEffectiveCapacity || 1;
            break;
        default:
            currentYMax = 1;
    }
    
    // Recalculate SVG coordinates using current scaling
    const recalculatedMin = {
        tau: rawMinPoint.tau,
        value: rawMinPoint.value,
        x: 50 + (rawMinPoint.tau / currentXMax) * 200,
        y: 170 - (rawMinPoint.value / currentYMax) * 120
    };
    
    const recalculatedMax = {
        tau: rawMaxPoint.tau,
        value: rawMaxPoint.value,
        x: 50 + (rawMaxPoint.tau / currentXMax) * 200,
        y: 170 - (rawMaxPoint.value / currentYMax) * 120
    };
    
    return { 
        min: recalculatedMin, 
        max: recalculatedMax 
    };
}

function getCurrentImpulsiveBCHValue(mode) {
    const point = impulsiveBchOperatingPoints[mode];
    return point ? point.value : 0;
}

function toggleImpulsiveBCH() {
    showImpulsiveBCH = !showImpulsiveBCH;
    if (showImpulsiveBCH) {
        // Disable other graphs when enabling Impulsive BCH
        showTauGraph = false;
        showChannelCapacity = false;
        showBCH = false;
        showImpulsiveCapacityGraph = false;
        showImpulsive3d = false;
        debouncedImpulsiveBCHGraphUpdate();
    }
}

// Toggle function for the policy
function toggleImpulsiveBCHPolicy() {
    impulsiveBchPolicy = impulsiveBchPolicy === 'with_upper' ? 'no_upper' : 'with_upper';
    if (showImpulsiveBCH) {
        debouncedImpulsiveBCHGraphUpdate();
    }
}


function debugBCHCalculation(errorProb, erasureProb, bchN, bchD) {
    console.log(`🔍 DEBUG BCH(${bchN}, ${bchN - Math.floor((bchD-1)/2) * Math.log2(bchN+1)})`);
    console.log(`📊 Channel: P_error=${errorProb.toFixed(4)}, P_erasure=${erasureProb.toFixed(4)}`);
    console.log(`🔧 BCH: N=${bchN}, D=${bchD}, Max correctable errors=${Math.floor((bchD-1)/2)}`);
    
    const pCorrect = 1 - errorProb - erasureProb;
    console.log(`✅ P_correct=${pCorrect.toFixed(4)}`);
    
    let totalSuccessProb = 0;
    let validTermCount = 0;
    let significantTerms = [];
    
    // Simple version: just look at correctable patterns
    const maxErrors = Math.floor((bchD - 1) / 2);
    
    for (let e = 0; e <= maxErrors; e++) {
        for (let s = 0; s <= bchD - 1 - 2 * e; s++) {
            if (e + s > bchN) continue;
            
            const remaining = bchN - e - s;
            if (remaining < 0) continue;
            
            const combinations = multinomialCoefficient(bchN, e, s, remaining);
            const prob = combinations * 
                       Math.pow(errorProb, e) * 
                       Math.pow(erasureProb, s) * 
                       Math.pow(pCorrect, remaining);
            
            if (prob > 1e-10) { // Only log significant terms
                significantTerms.push({
                    e, s, remaining, combinations, prob,
                    description: `${e} errors, ${s} erasures, ${remaining} correct`
                });
            }
            
            totalSuccessProb += prob;
            validTermCount++;
        }
    }
    
    console.log(`📈 Total valid terms: ${validTermCount}`);
    console.log(`🎯 Success probability: ${totalSuccessProb.toFixed(6)}`);
    
    // Show top 5 most significant terms
    significantTerms.sort((a, b) => b.prob - a.prob);
    console.log(`🔝 Top contributing terms:`);
    for (let i = 0; i < Math.min(5, significantTerms.length); i++) {
        const term = significantTerms[i];
        console.log(`   ${term.description}: ${term.prob.toExponential(3)} (${(term.prob/totalSuccessProb*100).toFixed(1)}%)`);
    }
    
    // Sanity checks
    console.log(`🔍 Sanity checks:`);
    console.log(`   No noise case (e=0,s=0): ${multinomialCoefficient(bchN, 0, 0, bchN) * Math.pow(pCorrect, bchN)}`);
    console.log(`   Total probability check: P_error + P_erasure + P_correct = ${(errorProb + erasureProb + pCorrect).toFixed(6)}`);
    
    return totalSuccessProb;
}

// Test the current problematic case
function testCurrentBCH() {
    console.log("🧪 Testing current BCH case...");
    
    // Use the exact values from your display
    const errorProb = 0.005;
    const erasureProb = 0.721;
    const bchN = 15;
    const bchD = 5;  // From your display
    
    console.log("Using OLD implementation:");
    const oldResult = calculateBCHSuccessProbability_JS(errorProb, erasureProb, bchN, bchD);
    console.log(`Old result: ${oldResult.toFixed(6)}`);
    
    console.log("\nUsing DEBUG implementation:");
    const debugResult = debugBCHCalculation(errorProb, erasureProb, bchN, bchD);
    console.log(`Debug result: ${debugResult.toFixed(6)}`);
    
    // Quick manual check for no-error case
    const pCorrect = 1 - errorProb - erasureProb;
    const noErrorProb = Math.pow(pCorrect, bchN);
    console.log(`\n📋 Manual check - probability of NO errors/erasures: ${noErrorProb.toFixed(6)}`);
    console.log(`This alone should be higher than your 0.03% result!`);
}


function scrollToCredits(event) {
    // Prevent default behavior that might cause hash changes
    if (event) {
        event.preventDefault();
    }
    
    const creditsSection = document.querySelector('.acknowledgement-section');
    if (creditsSection) {
        creditsSection.scrollIntoView({ 
            behavior: 'smooth', 
            block: 'start' 
        });
    }
    
    // Ensure no hash is added
    if (window.history && window.history.replaceState) {
        window.history.replaceState(null, null, window.location.pathname + window.location.search);
    }
}

// Add this function to scroll to the credits section
window.scrollToCredits = function scrollToCredits(event) {
    // Prevent default behavior that might cause hash changes
    if (event) {
        event.preventDefault();
    }
    
    console.log('Scrolling to credits...'); // Debug log
    
    const creditsSection = document.querySelector('.acknowledgement-section');
    if (creditsSection) {
        creditsSection.scrollIntoView({ 
            behavior: 'smooth', 
            block: 'start' 
        });
    } else {
        console.warn('Credits section not found!');
    }
    
    // Ensure no hash is added
    if (window.history && window.history.replaceState) {
        window.history.replaceState(null, null, window.location.pathname + window.location.search);
    }
};



//!!!!!!!!!!!!!!!!!!!!!!!!!!! SCRIPT !!!!!!!!!!!!!!!!!!!!!!!!!!!
//!!!!!!!!!!!!!!!!!!!!!!!!!!! SCRIPT !!!!!!!!!!!!!!!!!!!!!!!!!!!
//!!!!!!!!!!!!!!!!!!!!!!!!!!! SCRIPT !!!!!!!!!!!!!!!!!!!!!!!!!!!
</script>

<div class="container">

  <div class="header-container">
  <h1 style="margin-top: -.5em;">To Erase or Not To Erase? <img src="SVG/Logo.svg" class="logo" /> </h1>


  <p class="description" style="margin-top: -1em; padding-right: 10vw; padding-left: 10vw;">
    Optimizing Erasure Thresholds in Noisy Binary Communication Channels: Analyzing Trade-Offs Between Erasure and Bit-Flip Errors for Improved Reliability and Capacity
  </p>

  <p class="intro-text">
     Declaring reliable erasures is crucial in several modern and emerging systems, ranging from quantum communications to distributed computing with stragglers. This work in progress has been going on at Rutgers University, ECE Department, in part through support from NSF Awards 2327509, 2122400, 2120262, 2007203.
  </p>
  <p class="intro-text call-to-action">
    Julio Contreras developed this tool under the direction of Professor Emina Soljanin and input from Hoang Ly Minh and Michael Schleppy. If it helps you decide whether to erase or not, let us know. <br/>
  </p> 

<!---->  <button class="credits-button" on:click={() => scrollToCredits()}>
          View Credits
      </button>
</div>
  <div class="sensitivity-container">
    <label>
      Adjust Slider Sensitivity:
      <select bind:value={stepSize}>
        <option value="1">Whole Number</option>
        <option value="0.1">1 Decimal (0.1)</option>
        <option value="0.01">2 Decimals (0.01)</option>
      </select>
    </label>

    <label>
      Mode:
      <select bind:value={mode} on:change={handleModeChange}>
        <option value="normal">Normal</option>
        <option value="baseline">Baseline</option>
        <option value="impulsive">Impulsive Noise</option>
      </select>
    </label>
  </div>

  <div class="slider-container">
    {#if mode === 'normal'}
        <h1 style="text-align: left; font-size: 1em; ">Signal 1 Centered At -1:</h1>
    {/if}
    <div class="slider-row">
      <label>
        {(mode === 'baseline' || mode === 'impulsive') ? 'σ (sigma) - Both Signals' : 'σ (sigma) 1'}:
        <input type="number" min="0.01" max="5" step={stepSize} bind:value={sigma1} on:input={validateSigma1} />
        <div class="slider-wrapper" on:wheel={e => handleSliderWheel(e, 'sigma1')}>
    <input type="range" min="0.01" max="5" step={stepSize} bind:value={sigma1} on:input={validateSigma1} />
  </div>
      </label>
      
      <!-- Show amplitude1 only in normal mode -->
      {#if mode === 'normal'}
        <label>
          Amplitude 1:
          <input type="number" min="0.01" max="5" step={stepSize} bind:value={amplitude1} on:input={validateAmplitude1} />
          <div class="slider-wrapper" on:wheel={e => handleSliderWheel(e, 'amplitude1')}>
            <input type="range" min="0.01" max="5" step={stepSize} bind:value={amplitude1} on:input={updatePlot} />
          </div>
        </label>
      {/if}
    </div>

    <!-- Show second sigma and amplitude row only in normal mode -->
    {#if mode === 'normal'}
    <h1 style="text-align: left; font-size: 1em;">Signal 2 Centered At 1:</h1>
      <div class="slider-row">
        <label>
          σ (sigma) 2:
          <input type="number" min="0.01" max="5" step={stepSize} bind:value={sigma2} on:input={validateSigma2} />
          <div class="slider-wrapper" on:wheel={e => handleSliderWheel(e, 'sigma2')}>
            <input type="range" min="0.01" max="5" step={stepSize} bind:value={sigma2} on:input={updatePlot} />
          </div>
        </label>
        <label>
          Amplitude 2:
          <input type="number" min="0.01" max="5" step={stepSize} bind:value={amplitude2} on:input={validateAmplitude2} />
          <div class="slider-wrapper" on:wheel={e => handleSliderWheel(e, 'amplitude2')}>
            <input type="range" min="0.01" max="5" step={stepSize} bind:value={amplitude2} on:input={updatePlot} />
          </div>
        </label>
      </div>
    {/if}
    
    <div class="threshold-row">
      <div class="threshold-container">
        <div class="threshold-label-container">
          <label>
            Erasure Threshold (τ):
              <input 
              type="number" 
              min="0" 
              max="20" 
              step={stepSize} 
              bind:value={threshold} 
              on:change={validateThreshold}
              on:blur={validateThreshold}
            />
          </label>
        </div>


        <div class="threshold-slider-wrapper" on:wheel={e => handleSliderWheel(e, 'threshold')}>
          <input type="range" min="0" max="20" step={stepSize} bind:value={threshold} on:input={updatePlot} />
        </div>
      </div>

      {#if mode === 'impulsive'}
    <div class="threshold-container alpha-slider-container fade-in">
      <div class="threshold-label-container">
        <label>
          Upper Erasure Threshold (α):
            <input 
              type="number" 
              min="0"
              max="20" 
              step={stepSize} 
              bind:value={alphaThreshold} 
              on:change={validateAlphaThreshold}
              on:blur={validateAlphaThreshold}
            />
        </label>
      </div>
      <div class="threshold-slider-wrapper" on:wheel={e => handleSliderWheel(e, 'alphaThreshold')}>
        <input 
          type="range" 
          min="0"
          max="20" 
          step={stepSize} 
          bind:value={alphaThreshold} 
          on:input={updatePlot}
        />
      </div>
      
      {#if alphaThreshold < threshold}
        <div class="warning-text-small">
          ⚠️ Warning: α should be ≥ τ
        </div>
      {/if}
      </div>

          <div class="impulsive-q-slider-container">
    <div class="impulsive-q-label-container">
      <label>
        Impulsive Noise Probability (q):
        <input 
          type="number" 
          min="0" 
          max="1" 
          step="0.01" 
          bind:value={q} 
          on:input={validateQ}
        />
        The probability an impulse occurs during transmission. Higher q = impulses are more frequent, typically lowering overall channel capacity.

      </label>
    </div>
    <div class="impulsive-q-slider-wrapper" on:wheel={e => handleQSliderWheel(e)}>
      <input type="range" min="0" max="1" step="0.01" bind:value={q} on:input={debouncedImpulsiveCapacityUpdate} />
    </div>
  </div>
  <div class="impulsive-k-slider-container">
  <div class="impulsive-k-label-container">
    <label>
      Impulse Amplitude Multiple (k):
      <input 
        type="number" 
        min="0.5" 
        max="10" 
        step="0.1" 
        bind:value={impulsiveK} 
        on:input={validateImpulsiveK}
      />
      A = ±k×σ.  Higher k = stronger impulses more likely to dominate decisions without upper erasures.
    </label>
  </div>
  
  <div class="impulsive-k-slider-wrapper" on:wheel={e => handleImpulsiveKSliderWheel(e)}>
    <input type="range" min="0.5" max="10" step="0.1" bind:value={impulsiveK} on:input={debouncedImpulsiveCapacityUpdate} />
  </div>
  <div class="k-guidance">
    <span
    class="k-category {impulsiveK >= 0.5 && impulsiveK < 2 ? 'active' : ''}"
    style="--active-bg: rgba(65, 88, 208, 0.3); --active-color: #A3B3FF;"
  >
    Weak (0.5-2)
  </span>

  <span
    class="k-category {impulsiveK >= 2 && impulsiveK < 4 ? 'active' : ''}"
    style="--active-bg: rgba(200, 80, 192, 0.3); --active-color: #F3A7FF;"
  >
    Moderate (2-4)
  </span>

  <span
    class="k-category {impulsiveK >= 4 && impulsiveK < 6 ? 'active' : ''}"
    style="--active-bg: rgba(200, 80, 192, 0.3); --active-color: #F3A7FF;"
  >
    Large (4-6)
  </span>

  <span
    class="k-category {impulsiveK >= 6 ? 'active' : ''}"
    style="--active-bg: rgba(255, 204, 112, 0.3); --active-color: #FFCC70;"
  >
    Very Large (6+)
  </span>
  </div>
</div>
    {/if}



      <div class="threshold-container" style="flex-direction: row; display: flex; gap: 20px;">
      {#if mode !== 'impulsive'}
      <div class="toggle-container">
        <label class="toggle-switch">
          <input type="checkbox" bind:checked={showTauGraph}>
          <span class="toggle-slider"></span>
        </label>
        <span style="padding-left: 20%;">Show Tau-based Analysis Graph</span>
      </div>
      
        <div class="toggle-container">
        <label class="toggle-switch">
          <input type="checkbox" bind:checked={showChannelCapacity}>
          <span class="toggle-slider"></span>
        </label>
        <span style="padding-left: 20%;">Show Channel Capacity & Probabilities Graphs</span>
      </div>

      <div class="toggle-container">
        <label class="toggle-switch">
          <input type="checkbox" bind:checked={scaleBEC}>
          <span class="toggle-slider"></span>
        </label>
        <span style="padding-left: 20%;">Show Binary Input Error & Erasure Channel (BIEEC)</span>
      </div>
     {/if} 

    {#if mode === 'impulsive'}
      <div class="toggle-container">
        <label class="toggle-switch">
          <input type="checkbox" bind:checked={showImpulsiveCapacityGraph}>
          <span class="toggle-slider"></span>
        </label>
        <span style="padding-left: 20%;">Show Impulsive Noise Capacity vs τ & α Graph for Different Policies</span>
      </div>

      <div class="toggle-container">
        <label class="toggle-switch">
          <input type="checkbox" bind:checked={showImpulsive3d}>
          <span class="toggle-slider"></span>
        </label>
        <span style="padding-left: 20%;">Show Impulsive Noise Capacity 3D Graph & Heatmap</span>
      </div>

      <div class="toggle-container">
        <label class="toggle-switch">
          <input type="checkbox" bind:checked={scaleImpBIEEC}>
          <span class="toggle-slider"></span>
        </label>
        <span style="padding-left: 20%;">Show Impulsive Noise Binary Input Error & Erasure Channel (ImpBIEEC)</span>
      </div>
     {/if}  
  </div>
    </div>
  
</div>
  {#if disclaimerText}
    <div class="disclaimer {mode}">
      {disclaimerText}
    </div>
  {/if}
  <!-- Wrap the two plots in a flex container -->
  <div class="plots-wrapper" style="display: flex; gap: 20px; align-items: flex-start;">
    <!-- Main Plot container remains as is -->
    

    <div bind:this={plotDiv} class="plot-container"></div>
    
    <!-- RIGHT: Channel Capacity and BEC stacked vertically -->
  <div class="right-plots-column" style="display: flex; flex-direction: column; gap: 0.2vh;">
    <!-- CONDITIONAL Toggle Button - Only shows when Channel Capacity is enabled -->

{#if showTauGraph}
  <div class="tau-mode-toggle">
    <span class="tau-mode-label {tauGraphMode === 'capacity' ? 'active' : 'inactive'}" 
          data-mode="capacity"
          on:click={() => {tauGraphMode = 'capacity'; debouncedTauUpdate();}}>
      Capacity
    </span>
    
    <span class="tau-mode-label {tauGraphMode === 'error' ? 'active' : 'inactive'}"
          data-mode="error"  
          on:click={() => {tauGraphMode = 'error'; debouncedTauUpdate();}}>
      Error
    </span>
    
    <span class="tau-mode-label {tauGraphMode === 'erasure' ? 'active' : 'inactive'}"
          data-mode="erasure"
          on:click={() => {tauGraphMode = 'erasure'; debouncedTauUpdate();}}>
      Erasure
    </span>
    
  </div>

  <!-- SNR Overlay Toggle - Only visible in baseline mode when capacity is selected -->
{/if}


<!-- NEW: Tau Graph Container -->
<div class="tau-graph-container" 
     style="width: {showTauGraph ? '400px' : '1px'}; height: {showTauGraph ? '300px' : '1px'}; 
             margin-top: {showTauGraph ? '20px' : '0px'};">

  <svg viewBox="0 0 300 300" preserveAspectRatio="xMidYMid meet">
    <defs>
      <!-- Signal-based gradient for primary curve -->
      <linearGradient id="tauCurveGradient" x1="0" y1="0" x2="250" y2="0" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="{getTauGraphCurveGradient().stop1}"/>
        <stop offset="50%" stop-color="{getTauGraphCurveGradient().stop2}"/>
        <stop offset="100%" stop-color="{getTauGraphCurveGradient().stop3}"/>
      </linearGradient>
      
      <!-- SNR curve gradient -->
      <linearGradient id="snrCurveGradient" x1="0" y1="0" x2="250" y2="0" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="#fa8072"/>
        <stop offset="50%" stop-color="#ff6b6b"/>
        <stop offset="100%" stop-color="#fa8072"/>
      </linearGradient>
    </defs>
          
    <!-- Title with SNR indication -->
    <text x="150" y="20" text-anchor="middle" fill="white" font-size="12" font-weight="bold">
      <tspan x="150" dy="0">
        {tauGraphMode === 'capacity' ? 'Capacity vs τ' : 
        tauGraphMode === 'error' ? 'Error Probability vs τ' : 
        tauGraphMode === 'erasure' ? 'Erasure Probability vs τ' :
        'SNR Upper Bound vs τ'}
        {#if showSNRCurve && tauGraphMode === 'capacity' && mode === 'baseline'}
          <tspan fill="#fa8072"> + SNR</tspan>
        {/if}
      </tspan>
    </text>
    
    <!-- Axes -->
    <line x1="50" y1="170" x2="250" y2="170" stroke="white" stroke-width="1"/>
    <line x1="50" y1="50" x2="50" y2="170" stroke="white" stroke-width="1"/>
    
    <!-- X-axis labels (Dynamic τ values) -->
    <text x="50" y="185" text-anchor="middle" fill="white" font-size="8">0</text>
    <text x="100" y="185" text-anchor="middle" fill="white" font-size="8">{(impulsiveCapacityFinalXMax * 0.25).toFixed(currentXAxis === 'alpha' ? 2 : 1)}</text>
    <text x="150" y="185" text-anchor="middle" fill="white" font-size="8">{(impulsiveCapacityFinalXMax * 0.5).toFixed(currentXAxis === 'alpha' ? 2 : 1)}</text>
    <text x="200" y="185" text-anchor="middle" fill="white" font-size="8">{(impulsiveCapacityFinalXMax * 0.75).toFixed(currentXAxis === 'alpha' ? 2 : 1)}</text>
    <text x="250" y="185" text-anchor="middle" fill="white" font-size="8">{impulsiveCapacityFinalXMax.toFixed(currentXAxis === 'alpha' ? 2 : 1)}</text>

    <text x="150" y="198" text-anchor="middle" fill="white" font-size="10">
      {currentXAxis === 'tau' ? 'Threshold τ (tau)' : 'Impulse Probability α (alpha)'}
    </text>
    
    <!-- Y-axis labels (2 decimal places) -->
    <text x="45" y="175" text-anchor="end" fill="white" font-size="8">0.00</text>
    <text x="45" y="140" text-anchor="end" fill="white" font-size="8">{(tauGraphYMax * 0.25).toFixed(2)}</text>
    <text x="45" y="110" text-anchor="end" fill="white" font-size="8">{(tauGraphYMax * 0.5).toFixed(2)}</text>
    <text x="45" y="80" text-anchor="end" fill="white" font-size="8">{(tauGraphYMax * 0.75).toFixed(2)}</text>
    <text x="45" y="55" text-anchor="end" fill="white" font-size="8">{tauGraphYMax.toFixed(2)}</text>

    <!-- Y-axis title (rotated) with selector color -->
    <text x="25" y="110" text-anchor="middle" fill="{getTauGraphColor(tauGraphMode)}" font-size="10" 
          transform="rotate(-90 25 110)">
      {tauGraphMode === 'capacity' ? 'Capacity' : 
      tauGraphMode === 'error' ? 'Error Probability' : 
      tauGraphMode === 'erasure' ? 'Erasure Probability' :
      'SNR Capacity (Upper Bound)'}
      {#if showSNRCurve && tauGraphMode === 'capacity' && mode === 'baseline'}
        <tspan fill="#fa8072"> + SNR</tspan>
      {/if}
    </text>
    
    <!-- Grid lines -->
    {#each [0.25, 0.5, 0.75] as gridValue}
      <line x1="{50 + gridValue * 200}" y1="50" x2="{50 + gridValue * 200}" y2="170" 
            stroke="rgba(255,255,255,0.1)" stroke-width="0.5"/>
      <line x1="50" y1="{170 - gridValue * 120}" x2="250" y2="{170 - gridValue * 120}" 
            stroke="rgba(255,255,255,0.1)" stroke-width="0.5"/>
    {/each}
    
    <!-- Primary tau curve -->
    {#key tauGraphPoints}
      <path d="{generateCatmullRomPath(tauGraphPoints)}" 
          stroke="{getTauGraphColor(tauGraphMode)}" 
          stroke-width="3" 
          stroke-linecap="round"
          stroke-linejoin="round"
          fill="none"/>
    {/key}

    <!-- SNR curve overlay (only in baseline mode, capacity mode, when enabled) -->
{#if showSNRCurve && tauGraphMode === 'capacity' && mode === 'baseline' && snrCurvePoints.length > 0}
  {#key snrCurvePoints}
    <path d="{generateCatmullRomPath(snrCurvePoints)}" 
        stroke="#fa8072" 
        stroke-width="2" 
        stroke-linecap="round"
        stroke-linejoin="round"
        stroke-dasharray="8,4"
        fill="none"
        opacity="0.8"/>
  {/key}
  
  <!-- SNR reference point -->
  <circle cx="{tauOperatingPoint.x}" cy="{snrCurvePoints[Math.floor(snrCurvePoints.length/2)]?.y || 50}" r="3" 
          fill="#fa8072" 
          stroke="#fa8072" 
          stroke-width="1"
          opacity="0.8"
          on:mouseenter={(e) => showTooltip(e, `SNR Upper Bound: ${calculateSNRCapacity(sigma1, sigma2, amplitude1, amplitude2).toFixed(3)} bits/symbol`)}
          on:mousemove={(e) => showTooltip(e, `SNR Upper Bound: ${calculateSNRCapacity(sigma1, sigma2, amplitude1, amplitude2).toFixed(3)} bits/symbol`)}
          on:mouseleave={hideTooltip}/>
{/if}

    <!-- Min point for primary curve -->
    {#if tauGraphMinPoint}
      <circle cx="{tauGraphMinPoint.x}" cy="{tauGraphMinPoint.y}" r="5" 
              fill="none" stroke="white" stroke-width="2"
              on:mouseenter={(e) => showTooltip(e, `Min ${tauGraphMode}: ${tauGraphMinPoint.value.toFixed(3)} at τ=${tauGraphMinPoint.tau.toFixed(2)}`)}
              on:mousemove={(e) => showTooltip(e, `Min ${tauGraphMode}: ${tauGraphMinPoint.value.toFixed(3)} at τ=${tauGraphMinPoint.tau.toFixed(2)}`)}
              on:mouseleave={hideTooltip}/>
    {/if}

    <!-- Max point for primary curve -->
    {#if tauGraphMaxPoint}
      <circle cx="{tauGraphMaxPoint.x}" cy="{tauGraphMaxPoint.y}" r="5" 
              fill="none" stroke="white" stroke-width="2"
              on:mouseenter={(e) => showTooltip(e, `Max ${tauGraphMode}: ${tauGraphMaxPoint.value.toFixed(3)} at τ=${tauGraphMaxPoint.tau.toFixed(2)}`)}
              on:mousemove={(e) => showTooltip(e, `Max ${tauGraphMode}: ${tauGraphMaxPoint.value.toFixed(3)} at τ=${tauGraphMaxPoint.tau.toFixed(2)}`)}
              on:mouseleave={hideTooltip}/>
    {/if}

    <!-- Current operating point for primary curve -->
    <circle cx="{tauOperatingPoint.x}" cy="{tauOperatingPoint.y}" r="4" 
            fill="{getTauGraphColor(tauGraphMode)}" 
            stroke="{getTauGraphColor(tauGraphMode)}" 
            stroke-width="1"
            on:mouseenter={(e) => showTooltip(e, `Current: τ=${threshold.toFixed(2)}, ${tauGraphMode}=${getCurrentTauValue().toFixed(2)}`)}
            on:mousemove={(e) => showTooltip(e, `Current: τ=${threshold.toFixed(2)}, ${tauGraphMode}=${getCurrentTauValue().toFixed(2)}`)}
            on:mouseleave={hideTooltip}/>

    <!-- SNR reference point (if SNR curve is shown) -->
    {#if showSNRCurve && tauGraphMode === 'capacity' && mode === 'baseline' && snrCurvePoints.length > 0}
      <circle cx="{tauOperatingPoint.x}" cy="{snrCurvePoints[Math.floor(snrCurvePoints.length/2)]?.y || 50}" r="3" 
              fill="#fa8072" 
              stroke="#fa8072" 
              stroke-width="1"
              opacity="0.8"
              on:mouseenter={(e) => showTooltip(e, `SNR Upper Bound: ${calculateSNRCapacity(sigma1, sigma2, amplitude1, amplitude2).toFixed(3)} bits/symbol`)}
              on:mousemove={(e) => showTooltip(e, `SNR Upper Bound: ${calculateSNRCapacity(sigma1, sigma2, amplitude1, amplitude2).toFixed(3)} bits/symbol`)}
              on:mouseleave={hideTooltip}/>
    {/if}

    <!-- Current values display with SNR indication -->
<text x="150" y="45" text-anchor="middle" fill="{getTauGraphColor(tauGraphMode)}" font-size="9">
  Current: τ = {threshold.toFixed(2)}, {tauGraphMode} = {getCurrentTauValue().toFixed(2)}
  {#if showSNRCurve && tauGraphMode === 'capacity' && mode === 'baseline'}
    <tspan fill="#fa8072"> | SNR = {calculateSNRCapacity(sigma1, sigma2, amplitude1, amplitude2).toFixed(2)}</tspan>
  {/if}
</text>

    <!-- Info text -->
    <text x="150" y="210" text-anchor="middle" fill="white" font-size="8">
        (Hover ball for current values and white circles for min/max!)
    </text>
    <text x="150" y="220" text-anchor="middle" fill="white" font-size="8">
        [Line color indicates dominant signal]
        {#if showSNRCurve && tauGraphMode === 'capacity' && mode === 'baseline'}
          <tspan fill="#fa8072"> | Dashed = SNR bound</tspan>
        {/if}
    </text>
    <text x="150" y="230" text-anchor="middle" fill="orange" font-size="8">
        X-axis: 0 to {tauGraphXMax.toFixed(1)} (auto-scaled)
    </text>
  </svg>
</div>

{#if showImpulsiveCapacityGraph && mode === 'impulsive'}
  <div class="impulsive-capacity-mode-toggle">
    <span class="impulsive-capacity-mode-label {impulsiveCapacityMode === 'with_upper' ? 'active' : 'inactive'}" 
          data-mode="with_upper"
          on:click={() => {impulsiveCapacityMode = 'with_upper'; debouncedImpulsiveCapacityUpdate();}}>
      With Upper Erasures
    </span>


    
    <span class="impulsive-capacity-mode-label {impulsiveCapacityMode === 'no_upper' ? 'active' : 'inactive'}"
          data-mode="no_upper"  
          on:click={() => {impulsiveCapacityMode = 'no_upper'; debouncedImpulsiveCapacityUpdate();}}>
      No Upper Erasures
    </span>
  </div>

  <div class="impulsive-xaxis-toggle">
            <span class="xaxis-toggle-label">X-Axis:</span>
            <div class="xaxis-toggle-button {currentXAxis === 'tau' ? 'tau-active' : 'alpha-active'}" 
            on:click={toggleXAxis}>
                <div class="xaxis-option tau">tau</div>
                <div class="xaxis-option alpha">alpha</div>
            </div>
        </div>

{/if}

<!-- Impulsive Noise Capacity Graph Container -->
<div class="impulsive-capacity-container" 
     style="width: {showImpulsiveCapacityGraph && mode === 'impulsive' ? '400px' : '1px'}; 
             height: {showImpulsiveCapacityGraph && mode === 'impulsive' ? '300px' : '1px'}; 
             margin-top: {showImpulsiveCapacityGraph && mode === 'impulsive' ? '20px' : '0px'};">

  <svg viewBox="0 0 300 300" preserveAspectRatio="xMidYMid meet">
    <defs>
      <!-- Gradient for with upper erasures -->
      <linearGradient id="impulsiveWithUpperGradient" x1="0" y1="0" x2="250" y2="0" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="#00FF26"/>
        <stop offset="50%" stop-color="#00CC20"/>
        <stop offset="100%" stop-color="#00FF26"/>
      </linearGradient>
      
      <!-- Gradient for no upper erasures -->
      <linearGradient id="impulsiveNoUpperGradient" x1="0" y1="0" x2="250" y2="0" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="#FF6600"/>
        <stop offset="50%" stop-color="#FF8800"/>
        <stop offset="100%" stop-color="#FF6600"/>
      </linearGradient>
    </defs>
          
    <!-- Title -->
    <text x="150" y="10" text-anchor="middle" fill="white" font-size="12" font-weight="bold">
      {#each (currentXAxis === 'tau' 
        ? `Impulsive Channel Capacity vs τ\n(fixed α = ${alphaThreshold.toFixed(1)})`
        : `Impulsive Channel Capacity vs α\n(fixed τ = ${threshold.toFixed(1)})`
      ).split('\n') as line, i}
        <tspan x="150" dy="{i === 0 ? 0 : '1.2em'}">{line}</tspan>
      {/each}
    </text>
    <text x="150" y="35" text-anchor="middle" fill="white" font-size="9">
      q = {q.toFixed(2)}, k = {impulsiveK.toFixed(1)} (A = ±{impulsiveK.toFixed(1)}σ)
    </text>
    
    <!-- Axes -->
    <line x1="50" y1="170" x2="250" y2="170" stroke="white" stroke-width="1"/>
    <line x1="50" y1="50" x2="50" y2="170" stroke="white" stroke-width="1"/>
    
    <!-- X-axis labels (Dynamic τ values) -->
    <text x="50" y="185" text-anchor="middle" fill="white" font-size="8">0</text>
    <text x="100" y="185" text-anchor="middle" fill="white" font-size="8">{(impulsiveCapacityFinalXMax * 0.25).toFixed(1)}</text>
    <text x="150" y="185" text-anchor="middle" fill="white" font-size="8">{(impulsiveCapacityFinalXMax * 0.5).toFixed(1)}</text>
    <text x="200" y="185" text-anchor="middle" fill="white" font-size="8">{(impulsiveCapacityFinalXMax * 0.75).toFixed(1)}</text>
    <text x="250" y="185" text-anchor="middle" fill="white" font-size="8">{impulsiveCapacityFinalXMax.toFixed(1)}</text>

    <text x="150" y="198" text-anchor="middle" fill="#ddd" font-size="11">
      {impulsiveGraphData.xAxisLabel}
    </text>

    <!-- Y-axis labels (Dynamic Capacity) -->
    <text x="45" y="175" text-anchor="end" fill="white" font-size="8">0.00</text>
    <text x="45" y="140" text-anchor="end" fill="white" font-size="8">{(impulsiveCapacityYMax * 0.25).toFixed(2)}</text>
    <text x="45" y="110" text-anchor="end" fill="white" font-size="8">{(impulsiveCapacityYMax * 0.5).toFixed(2)}</text>
    <text x="45" y="80" text-anchor="end" fill="white" font-size="8">{(impulsiveCapacityYMax * 0.75).toFixed(2)}</text>
    <text x="45" y="55" text-anchor="end" fill="white" font-size="8">{impulsiveCapacityYMax.toFixed(2)}</text>

    <!-- Y-axis title (rotated) -->
    <text x="25" y="110" text-anchor="middle" fill="white" font-size="10" 
          transform="rotate(-90 25 110)">
      Capacity (bits/symbol)
    </text>
    
    <!-- Grid lines -->
    {#each [0.25, 0.5, 0.75] as gridValue}
      <line x1="{50 + gridValue * 200}" y1="50" x2="{50 + gridValue * 200}" y2="170" 
            stroke="rgba(255,255,255,0.1)" stroke-width="0.5"/>
      <line x1="50" y1="{170 - gridValue * 120}" x2="250" y2="{170 - gridValue * 120}" 
            stroke="rgba(255,255,255,0.1)" stroke-width="0.5"/>
    {/each}
    
    <!-- With Upper Erasures curve -->
    {#if impulsiveCapacityPoints.length > 0}
      <path d="{generateCatmullRomPath(impulsiveCapacityPoints)}" 
            stroke="url(#impulsiveWithUpperGradient)" 
            stroke-width="3" 
            stroke-linecap="round"
            stroke-linejoin="round"
            stroke-dasharray="{impulsiveCapacityMode === 'with_upper' ? 'none' : '8,4'}"
            fill="none"
            opacity="{impulsiveCapacityMode === 'with_upper' ? 1 : 0.6}"/>
    {/if}
    
    <!-- No Upper Erasures curve -->
    {#if impulsiveCapacityNoUpperPoints.length > 0}
      <path d="{generateCatmullRomPath(impulsiveCapacityNoUpperPoints)}" 
            stroke="url(#impulsiveNoUpperGradient)" 
            stroke-width="3" 
            stroke-linecap="round"
            stroke-linejoin="round"
            stroke-dasharray="{impulsiveCapacityMode === 'no_upper' ? 'none' : '8,4'}"
            fill="none"
            opacity="{impulsiveCapacityMode === 'no_upper' ? 1 : 0.6}"/>
    {/if}
    
    <!-- Min point (white circle) -->
    {#if impulsiveCapacityMinPoint}
      <circle cx="{impulsiveCapacityMinPoint.x}" cy="{impulsiveCapacityMinPoint.y}" r="5" 
              fill="none" stroke="white" stroke-width="2"
              on:mouseenter={(e) => showTooltip(e, `Min Capacity: ${impulsiveCapacityMinPoint.capacity.toFixed(3)} bits/symbol at τ=${impulsiveCapacityMinPoint.tau.toFixed(2)}`)}
              on:mousemove={(e) => showTooltip(e, `Min Capacity: ${impulsiveCapacityMinPoint.capacity.toFixed(3)} bits/symbol at τ=${impulsiveCapacityMinPoint.tau.toFixed(2)}`)}
              on:mouseleave={hideTooltip}/>
    {/if}

    <!-- Max point (white circle) -->
    {#if impulsiveCapacityMaxPoint}
      <circle cx="{impulsiveCapacityMaxPoint.x}" cy="{impulsiveCapacityMaxPoint.y}" r="5" 
              fill="none" stroke="white" stroke-width="2"
              on:mouseenter={(e) => showTooltip(e, `Max Capacity: ${impulsiveCapacityMaxPoint.capacity.toFixed(3)} bits/symbol at τ=${impulsiveCapacityMaxPoint.tau.toFixed(2)}`)}
              on:mousemove={(e) => showTooltip(e, `Max Capacity: ${impulsiveCapacityMaxPoint.capacity.toFixed(3)} bits/symbol at τ=${impulsiveCapacityMaxPoint.tau.toFixed(2)}`)}
              on:mouseleave={hideTooltip}/>
    {/if}
    
    <!-- Current operating point -->
    <circle cx="{impulsiveCapacityOperatingPoint.x}" cy="{impulsiveCapacityOperatingPoint.y}" r="4" 
        fill="{getImpulsiveCapacityColor(impulsiveCapacityMode)}" 
        stroke="{getImpulsiveCapacityColor(impulsiveCapacityMode)}" 
        stroke-width="1"
        on:mouseenter={(e) => showTooltip(e, `Current: ${currentXAxis}=${currentXAxis === 'tau' ? threshold.toFixed(2) : alphaThreshold.toFixed(2)}, C=${(impulsiveCapacityOperatingPoint?.capacity || 0).toFixed(3)} bits/symbol (With Upper: ${(impulsiveCapacityOperatingPoint?.capacityWithUpper || 0).toFixed(3)}, No Upper: ${(impulsiveCapacityOperatingPoint?.capacityNoUpper || 0).toFixed(3)})`)}
        on:mousemove={(e) => showTooltip(e, `Current: ${currentXAxis}=${currentXAxis === 'tau' ? threshold.toFixed(2) : alphaThreshold.toFixed(2)}, C=${(impulsiveCapacityOperatingPoint?.capacity || 0).toFixed(3)} bits/symbol (With Upper: ${(impulsiveCapacityOperatingPoint?.capacityWithUpper || 0).toFixed(3)}, No Upper: ${(impulsiveCapacityOperatingPoint?.capacityNoUpper || 0).toFixed(3)})`)}
        on:mouseleave={hideTooltip}/>

    <!-- Current values display -->
     <defs>
  <linearGradient id="tauTextGradient" x1="0%" y1="0%" x2="100%" y2="100%">
    <stop offset="0%" stop-color="#FFD700" />
    <stop offset="100%" stop-color="#FF8C00" />
  </linearGradient>

  <linearGradient id="alphaTextGradient" x1="0%" y1="0%" x2="100%" y2="100%">
    <stop offset="0%" stop-color="#C850C0" />
    <stop offset="100%" stop-color="#FF6600" />
  </linearGradient>
</defs>
    <text
  x="150"
  y="45"
  text-anchor="middle"
  font-size="9.5"
  font-weight="bold"
  fill="{currentXAxis === 'tau' ? 'url(#tauTextGradient)' : 'url(#alphaTextGradient)'}"
>
  {#if currentXAxis === 'tau'}
    Current: τ = {threshold.toFixed(2)}, C = {(impulsiveCapacityOperatingPoint?.capacity || 0).toFixed(2)}
  {:else}
    Current: α = {alphaThreshold.toFixed(2)}, C = {(impulsiveCapacityOperatingPoint?.capacity || 0).toFixed(2)}
  {/if}
</text>

    <!-- Info text -->
    <text x="150" y="210" text-anchor="middle" fill="white" font-size="8">
        (Hover ball for current values and white circles for min/max!)
    </text>
{#if impulsiveCapacityMode === 'with_upper'}
      <text x="150" y="220" text-anchor="middle" fill="white" font-size="8">
        Legend: <tspan fill="#00FF26">—</tspan> Upper Erasures, <tspan fill="#FF6600">--</tspan> No Upper Erasures
    </text>
{/if}
{#if impulsiveCapacityMode === 'no_upper'}
      <text x="150" y="220" text-anchor="middle" fill="white" font-size="8">
        Legend: <tspan fill="#00FF26">--</tspan> Upper Erasures, <tspan fill="#FF6600">—</tspan> No Upper Erasures
    </text>
{/if}
    
    <text x="150" y="230" text-anchor="middle" fill="orange" font-size="8">
        X-axis: 0 to {impulsiveCapacityFinalXMax.toFixed(1)} (auto-scaled from base {impulsiveCapacityBaseXMax.toFixed(1)})
    </text>

    <!-- Visual indicator when range is expanded beyond base -->
    {#if impulsiveCapacityFinalXMax > impulsiveCapacityBaseXMax * 1.1}
      <text x="150" y="240" text-anchor="middle" fill="#FFD700" font-size="7">
        ⚡ Range expanded for {currentXAxis === 'tau' ? 'τ' : 'α'} visibility
      </text>
    {/if}
  </svg>
</div>

{#if showChannelCapacity}
  <div class="capacity-mode-toggle">
    <span class="capacity-mode-label {showCapacityVsError ? 'active' : 'inactive'}"
    data-mode="errorprobability"
          on:click={() => showCapacityVsError = true}>
      Capacity vs Error Probability
    </span>
    
    <span class="capacity-mode-label {!showCapacityVsError ? 'active' : 'inactive'}"
    data-mode="erasureprobability"
          on:click={() => showCapacityVsError = false}>
      Capacity vs Erasure Probability
    </span>
  </div>
{/if}
    <!-- Channel Capacity container -->
<div class="capacity-container" 
     style="width: {showChannelCapacity && !showCapacityVsError ? '400px' : '1px'}; height: {showChannelCapacity && !showCapacityVsError ? '300px' : '1px'}; 
             margin-top: {showChannelCapacity && !showCapacityVsError ? '20px' : '0px'};">

  <!-- existing SVG content stays exactly the same -->
  <svg viewBox="0 0 300 300" preserveAspectRatio="xMidYMid meet">
    <defs>
      <linearGradient id="capacityGradient" x1="0" y1="0" x2="250" y2="0" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="{dynamicCapacityGradient.stop1}"/>
        <stop offset="50%" stop-color="{dynamicCapacityGradient.stop2}"/>
        <stop offset="100%" stop-color="{dynamicCapacityGradient.stop3}"/>
      </linearGradient>
    </defs>
          
    <!-- Title -->
    <text x="150" y="20" text-anchor="middle" fill="white" font-size="12" font-weight="bold">
      Channel Capacity C(ε,p)
    </text>
    <text x="150" y="35" text-anchor="middle" fill="white" font-size="10">
      C = (1 - H(p)) × (1 - ε)
    </text>
    
    <!-- Axes -->
    <line x1="50" y1="170" x2="250" y2="170" stroke="white" stroke-width="1"/>
    <line x1="50" y1="50" x2="50" y2="170" stroke="white" stroke-width="1"/>
    
    <!-- X-axis labels (ε - erasure probability) -->
<text x="50" y="185" text-anchor="middle" fill="white" font-size="8">0</text>
<text x="100" y="185" text-anchor="middle" fill="white" font-size="8">0.25</text>
<text x="150" y="185" text-anchor="middle" fill="white" font-size="8">0.5</text>
<text x="200" y="185" text-anchor="middle" fill="white" font-size="8">0.75</text>
<text x="250" y="185" text-anchor="middle" fill="white" font-size="8">1.0</text>


    <text x="150" y="198" text-anchor="middle" fill="white" font-size="10">
      Erasure Probability (ε)
    </text>
    
    <!-- Y-axis labels (Capacity) -->
   <text x="45" y="175" text-anchor="end" fill="white" font-size="8">0</text>
<text x="45" y="140" text-anchor="end" fill="white" font-size="8">{(capacityCurveCapacityYMax * 0.25).toFixed(2)}</text>
<text x="45" y="110" text-anchor="end" fill="white" font-size="8">{(capacityCurveCapacityYMax * 0.5).toFixed(2)}</text>
<text x="45" y="80" text-anchor="end" fill="white" font-size="8">{(capacityCurveCapacityYMax * 0.75).toFixed(2)}</text>
<text x="45" y="55" text-anchor="end" fill="white" font-size="8">{capacityCurveCapacityYMax.toFixed(2)}</text>


    <text x="150" y="230" text-anchor="middle" fill="orange" font-size="8">
  Erasure: 0-1 fixed, Capacity: dynamically scaled
</text>

    <!-- Y-axis title (rotated) -->
    <text x="25" y="110" text-anchor="middle" fill="white" font-size="10" 
          transform="rotate(-90 25 110)">
      Capacity (bits/symbol)
    </text>
    
    <!-- Grid lines -->
    {#each [0.25, 0.5, 0.75] as gridValue}
      <line x1="{50 + gridValue * 200}" y1="50" x2="{50 + gridValue * 200}" y2="170" 
            stroke="rgba(255,255,255,0.1)" stroke-width="0.5"/>
      <line x1="50" y1="{170 - gridValue * 120}" x2="250" y2="{170 - gridValue * 120}" 
            stroke="rgba(255,255,255,0.1)" stroke-width="0.5"/>
    {/each}
    
    <!-- Capacity curve -->
    {#key capacityCurvePoints}
      <path d="{generateCatmullRomPath(capacityCurvePoints)}" 
            stroke="url(#capacityGradient)" 
            stroke-width="3" 
            stroke-linecap="round"
            stroke-linejoin="round"
            fill="none"/>
    {/key}
    
    <!-- Current operating point -->
    <circle cx="{currentOperatingPoint.x}" cy="{currentOperatingPoint.y}" r="4" 
            fill="#00FF00" stroke="#00FF00" stroke-width="1"
            on:mouseenter={(e) => showTooltip(e, `Current: ε=${(intrinsicErasureProbability*100).toFixed(1)}%, C=${currentCapacity.toFixed(3)} bits/symbol`)}
            on:mousemove={(e) => showTooltip(e, `Current: ε=${(intrinsicErasureProbability*100).toFixed(1)}%, C=${currentCapacity.toFixed(3)} bits/symbol`)}
            on:mouseleave={hideTooltip}/>

    {#if capacityCurveMinPoint}
      <circle cx="{capacityCurveMinPoint.x}" cy="{capacityCurveMinPoint.y}" r="5" 
              fill="none" stroke="white" stroke-width="2"
              on:mouseenter={(e) => showTooltip(e, `Min Capacity: ${capacityCurveMinPoint.capacity.toFixed(3)} bits/symbol at τ=${capacityCurveMinPoint.threshold.toFixed(2)}`)}
              on:mousemove={(e) => showTooltip(e, `Min Capacity: ${capacityCurveMinPoint.capacity.toFixed(3)} bits/symbol at τ=${capacityCurveMinPoint.threshold.toFixed(2)}`)}
              on:mouseleave={hideTooltip}/>
    {/if}

    {#if capacityCurveMaxPoint}
      <circle cx="{capacityCurveMaxPoint.x}" cy="{capacityCurveMaxPoint.y}" r="5" 
              fill="none" stroke="white" stroke-width="2"
              on:mouseenter={(e) => showTooltip(e, `Max Capacity: ${capacityCurveMaxPoint.capacity.toFixed(3)} bits/symbol at τ=${capacityCurveMaxPoint.threshold.toFixed(2)}`)}
              on:mousemove={(e) => showTooltip(e, `Max Capacity: ${capacityCurveMaxPoint.capacity.toFixed(3)} bits/symbol at τ=${capacityCurveMaxPoint.threshold.toFixed(2)}`)}
              on:mouseleave={hideTooltip}/>
    {/if}
    
    <!-- Current values display -->
    <text x="150" y="45" text-anchor="middle" fill="#00FF00" font-size="9">
      Current: C = {currentCapacity.toFixed(3)} bits/symbol
    </text>

    <text x="150" y="210" text-anchor="middle" fill="white" font-size="8">
        (Hover ball to see current values and white circle for min/max!)
    </text>
    <text x="150" y="220" text-anchor="middle" fill="white" font-size="8">
        [Line color indicates dominant signal]
    </text>
  </svg>
</div>
<section class="viz-two-up">
{#if showImpulsive3d && mode === 'impulsive'}
  <div class="impulsive-3d-container fade-in">
    <div class="impulsive-3d-header">
      <h2>Impulsive Noise Capacity: 3D Surface & Heatmap Analysis</h2>
      <p class="impulsive-3d-description">
        Explore how channel capacity varies across both τ (lower erasure threshold) and α (upper erasure threshold) 
        dimensions under impulsive noise conditions. Compare different erasure policies to optimize performance.
      </p>
    </div>
    
    <div class="impulsive-controls-container">
  <div class="control-row">
    <div class="control-group-label">Policy:</div>
    <div class="control-options">
      <div
        class="impulsive-capacity-mode-label"
        class:active={impulsive3dPolicy === 'with_upper'}
        data-mode="with_upper"
        on:click={() => {impulsive3dPolicy = 'with_upper'; debouncedImpulsive3dUpdate();}}
        on:keypress={(e) => {if (e.key === 'Enter') {impulsive3dPolicy = 'with_upper'; debouncedImpulsive3dUpdate();}}}
        role="button"
        tabindex="0"
      >
        With Upper
      </div>
      <div
        class="impulsive-capacity-mode-label"
        class:active={impulsive3dPolicy === 'no_upper'}
        data-mode="no_upper"
        on:click={() => {impulsive3dPolicy = 'no_upper'; debouncedImpulsive3dUpdate();}}
        on:keypress={(e) => {if (e.key === 'Enter') {impulsive3dPolicy = 'no_upper'; debouncedImpulsive3dUpdate();}}}
        role="button"
        tabindex="0"
      >
        No Upper
      </div>
    </div>
  </div>

  <div class="control-row">
    <div class="control-group-label">View:</div>
    <div class="control-options">
      <div
        class="impulsive-capacity-mode-label"
        class:active={show3dSurface}
        data-mode="3d_surface"
        on:click={handle3dViewToggle}
        on:keypress={(e) => {if (e.key === 'Enter') handle3dViewToggle();}}
        role="button"
        tabindex="0"
      >
        3D Surface
      </div>
      <div
        class="impulsive-capacity-mode-label"
        class:active={show2dHeatmap}
        data-mode="2d_heatmap"
        on:click={handle2dViewToggle}
        on:keypress={(e) => {if (e.key === 'Enter') handle2dViewToggle();}}
        role="button"
        tabindex="0"
      >
        2D Heatmap
      </div>
    </div>
  </div>
</div>
    
    <div class="impulsive-3d-plot-container">
      <div id="impulsive-3d-plot" style="width: 100%; height: 400px;"></div>
    </div>
    
    <div class="impulsive-3d-info">
      <div class="policy-comparison">
        <div class="policy-card policy-with-upper">
          <h4>🟢 With Upper Erasures</h4>
          <p>Signals with |X| ≥ α are erased, reducing errors from large impulses but also reducing throughput.</p>
          <ul>
            <li>Better error protection</li>
            <li>Lower throughput</li>
            <li>More conservative approach</li>
          </ul>
        </div>
        
        <div class="policy-card policy-no-upper">
          <h4>🟠 No Upper Erasures</h4>
          <p>Only signals with |X| ≤ τ are erased. Large impulses may cause errors but throughput is higher.</p>
          <ul>
            <li>Higher throughput potential</li>
            <li>Vulnerable to large impulses</li>
            <li>More aggressive approach</li>
          </ul>
        </div>
      </div>
      
      <div class="interpretation-guide">
        <h4>Interpretation Guide:</h4>
        <ul>
          <li><strong>Bright regions:</strong> High capacity - optimal parameter combinations</li>
          <li><strong>Dark regions:</strong> Low capacity - suboptimal or invalid parameter combinations</li>
          <li><strong>Diagonal constraint:</strong> α must be ≥ τ for physical validity</li>
          <li><strong>Surface ridges:</strong> Indicate optimal trade-off curves between erasure policies</li>
        </ul>
      </div>
    </div>
  </div>
{/if}
</section>

<!-- NEW: Capacity vs Error Graph Container - Only shows when toggled AND Channel Capacity is enabled -->
<div class="error-capacity-container" 
     style="width: {showChannelCapacity && showCapacityVsError ? '400px' : '1px'}; height: {showChannelCapacity && showCapacityVsError ? '300px' : '1px'}; 
             margin-top: {showChannelCapacity && showCapacityVsError ? '20px' : '0px'};">

  <svg viewBox="0 0 300 300" preserveAspectRatio="xMidYMid meet">
    <defs>
      <linearGradient id="errorCapacityGradient" x1="0" y1="0" x2="250" y2="0" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="{dynamicCapacityGradient.stop1}"/>
        <stop offset="50%" stop-color="{dynamicCapacityGradient.stop2}"/>
        <stop offset="100%" stop-color="{dynamicCapacityGradient.stop3}"/>
      </linearGradient>
    </defs>
          
    <!-- Title -->
    <text x="150" y="20" text-anchor="middle" fill="white" font-size="12" font-weight="bold">
      Channel Capacity C(p,ε)
    </text>
    <text x="150" y="35" text-anchor="middle" fill="white" font-size="10">
      C = (1 - H(p)) × (1 - ε)
    </text>
    
    <!-- Axes -->
    <line x1="50" y1="170" x2="250" y2="170" stroke="white" stroke-width="1"/>
    <line x1="50" y1="50" x2="50" y2="170" stroke="white" stroke-width="1"/>
    
    <!-- X-axis labels (Error Probability) - DYNAMIC -->
    <text x="50" y="185" text-anchor="middle" fill="white" font-size="8">0</text>
    <text x="100" y="185" text-anchor="middle" fill="white" font-size="8">{(capacityVsErrorXMax * 0.25).toFixed(2)}</text>
    <text x="150" y="185" text-anchor="middle" fill="white" font-size="8">{(capacityVsErrorXMax * 0.5).toFixed(2)}</text>
    <text x="200" y="185" text-anchor="middle" fill="white" font-size="8">{(capacityVsErrorXMax * 0.75).toFixed(2)}</text>
    <text x="250" y="185" text-anchor="middle" fill="white" font-size="8">{capacityVsErrorXMax.toFixed(2)}</text>

    <text x="150" y="198" text-anchor="middle" fill="white" font-size="10">
      Error Probability (p)
    </text>
    <text x="150" y="230" text-anchor="middle" fill="orange" font-size="8">
      Erasure: 0-1 fixed, Capacity: dynamically scaled
    </text>
    
    
    <!-- Y-axis labels (Capacity) - DYNAMIC -->
    <text x="45" y="175" text-anchor="end" fill="white" font-size="8">0</text>
    <text x="45" y="140" text-anchor="end" fill="white" font-size="8">{(capacityVsErrorYMax * 0.25).toFixed(2)}</text>
    <text x="45" y="110" text-anchor="end" fill="white" font-size="8">{(capacityVsErrorYMax * 0.5).toFixed(2)}</text>
    <text x="45" y="80" text-anchor="end" fill="white" font-size="8">{(capacityVsErrorYMax * 0.75).toFixed(2)}</text>
    <text x="45" y="55" text-anchor="end" fill="white" font-size="8">{capacityVsErrorYMax.toFixed(2)}</text>

    
    <!-- Y-axis title -->
    <text x="25" y="110" text-anchor="middle" fill="white" font-size="10" 
          transform="rotate(-90 25 110)">
      Capacity (bits/symbol)
    </text>
    
    <!-- Grid lines -->
    {#each [0.25, 0.5, 0.75] as gridValue}
      <line x1="{50 + gridValue * 200}" y1="50" x2="{50 + gridValue * 200}" y2="170" 
            stroke="rgba(255,255,255,0.1)" stroke-width="0.5"/>
      <line x1="50" y1="{170 - gridValue * 120}" x2="250" y2="{170 - gridValue * 120}" 
            stroke="rgba(255,255,255,0.1)" stroke-width="0.5"/>
    {/each}
    
    <!-- Capacity vs Error curve -->
    {#key capacityVsErrorCurvePoints}
      <path d="{generateCatmullRomPath(capacityVsErrorCurvePoints)}" 
            stroke="url(#errorCapacityGradient)" 
            stroke-width="3" 
            stroke-linecap="round"
            stroke-linejoin="round"
            fill="none"/>
    {/key}
    
    <!-- Error-based operating point -->
    <circle cx="{errorOperatingPoint.x}" cy="{errorOperatingPoint.y}" r="4" 
            fill="#C850C0" stroke="C850C0" stroke-width="1"
            on:mouseenter={(e) => showTooltip(e, `Current: p=${(intrinsicErrorProbability*100).toFixed(1)}%, C=${currentCapacity.toFixed(3)} bits/symbol`)}
            on:mousemove={(e) => showTooltip(e, `Current: p=${(intrinsicErrorProbability*100).toFixed(1)}%, C=${currentCapacity.toFixed(3)} bits/symbol`)}
            on:mouseleave={hideTooltip}/>
    
    <!-- Min/Max capacity points for Capacity vs Error -->
    {#if capacityVsErrorMinPoint}
      <circle cx="{capacityVsErrorMinPoint.x}" cy="{capacityVsErrorMinPoint.y}" r="5" 
              fill="none" stroke="white" stroke-width="2"
              on:mouseenter={(e) => showTooltip(e, `Min Capacity: ${capacityVsErrorMinPoint.capacity.toFixed(3)} bits/symbol at τ=${capacityVsErrorMinPoint.threshold.toFixed(2)}`)}
              on:mousemove={(e) => showTooltip(e, `Min Capacity: ${capacityVsErrorMinPoint.capacity.toFixed(3)} bits/symbol at τ=${capacityVsErrorMinPoint.threshold.toFixed(2)}`)}
              on:mouseleave={hideTooltip}/>
    {/if}

    {#if capacityVsErrorMaxPoint}
      <circle cx="{capacityVsErrorMaxPoint.x}" cy="{capacityVsErrorMaxPoint.y}" r="5" 
              fill="none" stroke="white" stroke-width="2"
              on:mouseenter={(e) => showTooltip(e, `Max Capacity: ${capacityVsErrorMaxPoint.capacity.toFixed(3)} bits/symbol at τ=${capacityVsErrorMaxPoint.threshold.toFixed(2)}`)}
              on:mousemove={(e) => showTooltip(e, `Max Capacity: ${capacityVsErrorMaxPoint.capacity.toFixed(3)} bits/symbol at τ=${capacityVsErrorMaxPoint.threshold.toFixed(2)}`)}
              on:mouseleave={hideTooltip}/>
    {/if}

    <!-- Current values display -->
    <text x="150" y="45" text-anchor="middle" fill="#FF6600" font-size="9">
      Current: C = {currentCapacity.toFixed(3)} bits/symbol
    </text>

    <text x="150" y="210" text-anchor="middle" fill="white" font-size="8">
        (Hover ball to see current values and white circle for min/max!)
    </text>
    <text x="150" y="220" text-anchor="middle" fill="white" font-size="8">
        [Line color indicates dominant signal]
    </text>
  </svg>
</div>



    <!-- New BEC container -->
    <div class="bec-container" style="width: {scaleBEC ? '400px' : '1px'};">

      <svg viewBox="0 0 270 180" preserveAspectRatio="xMidYMid meet" width="100%" height="auto">
        <defs>
          <linearGradient id="becGradient" x1="0" y1="0" x2="250" y2="0" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#4158D0"/>
            <stop offset="50%" stop-color="#C850C0"/>
            <stop offset="100%" stop-color="#FFCC70"/>
          </linearGradient>
        </defs>
        <filter id="glow" x="-50%" y="-50%" width="200%" height="200%">
          <feGaussianBlur in="SourceGraphic" stdDeviation="2" result="blur"/>
          <feMerge>
            <feMergeNode in="blur"/>
            <feMergeNode in="blur"/>
            <feMergeNode in="SourceGraphic"/>
          </feMerge>
        </filter>
        <text x="130" y="20" text-anchor="middle" fill="white" font-size="10">Per-Signal Breakdown</text>
        <text x="130" y="140" text-anchor="middle" fill="white" font-size="10">Binary Input Error & Erasure Channel</text>
        <text x="130" y="150" text-anchor="middle" fill="white" font-size="8">(Hover to see percentages!)</text>
        <text x="130" y="160" text-anchor="middle" fill="white" font-size="8">[Lines dissapear at 0.1% probability]</text>
        <!-- CONNECTION LINES WITH GRADIENT -->
      
      <!-- -1 in to -1 out -->

      <line x1="40" y1="40" x2="210" y2="40"
        role="presentation"
        stroke="blue"
        stroke-width="{correctBlueStyle.width}"
        stroke-linecap="round" 
        on:mouseenter={(e) => showTooltip(e, `${(correctBECBlue * 100).toFixed(2)}% Correct -1`)}
        on:mousemove={(e) => showTooltip(e, `${(correctBECBlue * 100).toFixed(2)}% Correct -1`)}
        on:mouseleave={hideTooltip} />

      <!-- 1 in to 1 out -->

      <line x1="40" y1="110" x2="210" y2="110"
        role="presentation"
        stroke="red"
        stroke-width="{correctRedStyle.width}"
        stroke-linecap="round" 
        on:mouseenter={(e) => showTooltip(e, `${(correctBECRed * 100).toFixed(2)}% Correct 1`)}
        on:mousemove={(e) => showTooltip(e, `${(correctBECRed * 100).toFixed(2)}% Correct 1`)}
        on:mouseleave={hideTooltip} />

      <!-- -1 in to erased -->

      <line x1="40" y1="40" x2="210" y2="75"
        role="presentation"
        stroke="green"
        stroke-width="{erasureBlueStyle.width}"
        stroke-linecap="round" 
        on:mouseenter={(e) => showTooltip(e, `${(erasureBlueComponent * 100).toFixed(2)}% Erased -1`)}
        on:mousemove={(e) => showTooltip(e, `${(erasureBlueComponent * 100).toFixed(2)}% Erased -1`)}
        on:mouseleave={hideTooltip} />

      <!-- 1 in to erased -->

      <line x1="40" y1="110" x2="210" y2="75"
        role="presentation"
        stroke="green"
        stroke-width="{erasureRedStyle.width}"
        stroke-linecap="round" 
        on:mouseenter={(e) => showTooltip(e, `${(erasureRedComponent * 100).toFixed(2)}% Erased 1`)}
        on:mousemove={(e) => showTooltip(e, `${(erasureRedComponent * 100).toFixed(2)}% Erased 1`)}
        on:mouseleave={hideTooltip} />

      <!-- Bit flip connections -->

      <line x1="40" y1="40" x2="210" y2="110"
        role="presentation"
        stroke="rgb(255, 0, 255)"
        stroke-width="{flipBlueStyle.width}"
        stroke-linecap="round"
        on:mouseenter={(e) => showTooltip(e, `${(bitflipBlueComponent * 100).toFixed(2)}% Bit Flip -1 to 1`)}
        on:mousemove={(e) => showTooltip(e, `${(bitflipBlueComponent * 100).toFixed(2)}% Bit Flip -1 to 1`)}
        on:mouseleave={hideTooltip} />


      <line x1="40" y1="110" x2="210" y2="40"
        role="presentation"
        stroke="rgb(255, 0, 255)"
        stroke-width="{flipRedStyle.width}"
        stroke-linecap="round" 
        on:mouseenter={(e) => showTooltip(e, `${(bitflipRedComponent * 100).toFixed(2)}% Bit Flip 1 to -1`)}
        on:mousemove={(e) => showTooltip(e, `${(bitflipRedComponent * 100).toFixed(2)}% Bit Flip 1 to -1`)}
        on:mouseleave={hideTooltip} />

        <!-- LEFT INPUTS -->
        <circle cx="30" cy="40" r="10" fill="#4158D0" />
        <text x="30" y="44" text-anchor="middle" fill="white" font-size="10">-1</text>
        <text x="10" y="44" text-anchor="end" fill="white" font-size="10">In</text>
        
        <circle cx="30" cy="110" r="10" fill="#FF4D4D" />
        <text x="30" y="114" text-anchor="middle" fill="white" font-size="10">1</text>
        <text x="10" y="114" text-anchor="end" fill="white" font-size="10">In</text>
        
        <!-- RIGHT OUTPUTS -->
        <circle cx="220" cy="40" r="10" fill="#4158D0" />
        <text x="220" y="44" text-anchor="middle" fill="white" font-size="10">-1</text>
        <text x="250" y="44" text-anchor="middle" fill="white" font-size="10">Out</text>

        <circle cx="220" cy="75" r="10" fill="green" />
        <text x="220" y="79" text-anchor="middle" fill="white" font-size="10">?</text>
        <text x="250" y="79" text-anchor="middle" fill="white" font-size="10">Erased</text>
        
        <circle cx="220" cy="110" r="10" fill="#FF4D4D" />
        <text x="220" y="114" text-anchor="middle" fill="white" font-size="10">1</text>
        <text x="250" y="114" text-anchor="middle" fill="white" font-size="10">Out</text>

        <text x="130" y="170" text-anchor="middle" fill="#FFD700" font-size="8">
          (Total probabilities: sum to 100% per input)
        </text>
      </svg>

      

      {#if tooltipVisible}
        <div class="svg-tooltip" style="top: {tooltipY}px; left: {tooltipX}px;">
          {tooltipText}
        </div>
      {/if}
    
{#if scaleBEC}
  <div class="probability-clarification">
    <h2>🔍 Channel Probabilities and Mutual Information</h2>
    
    <div style="font-size: .75em; color: #DDD;">
      <p><strong>1. Total Error Probability (p<sub>total</sub>):</strong> {(errorProbability * 100).toFixed(2)}%</p>
      <p><strong>2. Erasure Probability (ε):</strong> {(erasureProbability * 100).toFixed(2)}%</p>
      <p><strong>3. Conditional Error Probability (p<sub>conditional</sub>):</strong> 
        {((errorProbability / Math.max(1 - erasureProbability, 0.001)) * 100).toFixed(2)}% 
        <span style="font-style: italic;">(given that a symbol was not erased)</span>
      </p>
      
      <p style="margin-top: 10px;"><strong>4. Mutual Information I(X;Y):</strong></p>
      <p style="margin-left: 10px;">
        I(X;Y) = (1 − ε) × (1 − H(p<sub>conditional</sub>))  
        = <strong>{currentCapacity.toFixed(3)} bits</strong>
      </p>
      
      <p style="margin-top: 10px; font-size: 13px; color: #AAA;">
        <em>Note:</em> The error probability used in mutual information is conditional on receiving a symbol 
        (i.e., not erased), hence the division by (1 - ε).
      </p>
    </div>
  </div>
{/if}

    </div>    

    <!-- NEW: Binary Input with Upper & Lower Erasures Diagram -->
    <div class="impbieec-container" style="width: {scaleImpBIEEC ? '400px' : '1px'};">
  <svg viewBox="0 0 320 200" preserveAspectRatio="xMidYMid meet" width="100%" height="auto">
    <text x="160" y="20" text-anchor="middle" fill="white" font-size="10">
  <tspan x="160" dy="0">Impulsive Noise Binary Input</tspan>
  <tspan x="160" dy="12">Error &amp; Erasure Channel (ImpBIEEC)</tspan>
</text>

    <circle cx="30" cy="60" r="10" fill="#4158D0" />
    <text x="30" y="64" text-anchor="middle" fill="white" font-size="10">-1</text>
    <text x="10" y="64" text-anchor="end" fill="white" font-size="10">In</text>

    <circle cx="30" cy="140" r="10" fill="#FF4D4D" />
    <text x="30" y="144" text-anchor="middle" fill="white" font-size="10">1</text>
    <text x="10" y="144" text-anchor="end" fill="white" font-size="10">In</text>

    <circle cx="270" cy="40" r="10" fill="#4158D0" />
    <text x="270" y="44" text-anchor="middle" fill="white" font-size="10">-1</text>
    <text x="300" y="44" text-anchor="middle" fill="white" font-size="10">Out</text>

    <circle cx="270" cy="80" r="10" fill="green" />
    <text x="270" y="84" text-anchor="middle" fill="white" font-size="10">?L</text>
    <text x="300" y="84" text-anchor="middle" fill="white" font-size="10">Erase L</text>

    <circle cx="270" cy="120" r="10" fill="green" />
    <text x="270" y="124" text-anchor="middle" fill="white" font-size="10">?U</text>
    <text x="300" y="124" text-anchor="middle" fill="white" font-size="10">Erase U</text>

    <circle cx="270" cy="160" r="10" fill="#FF4D4D" />
    <text x="270" y="164" text-anchor="middle" fill="white" font-size="10">1</text>
    <text x="300" y="164" text-anchor="middle" fill="white" font-size="10">Out</text>

    <line x1="40" y1="60" x2="260" y2="40"
          stroke="blue"
          stroke-width="{pcImpWidth}"
          on:mouseenter={(e)=>showTooltip(e, `${(pcImp*100).toFixed(2)}% Correct`)}
          on:mousemove={(e)=>showTooltip(e, `${(pcImp*100).toFixed(2)}% Correct`)}
          on:mouseleave={hideTooltip} />

    <line x1="40" y1="60" x2="260" y2="160"
          stroke="magenta"
          stroke-width="{peImpWidth}"
          on:mouseenter={(e)=>showTooltip(e, `${(peImp*100).toFixed(2)}% Bit Flip`)}
          on:mousemove={(e)=>showTooltip(e, `${(peImp*100).toFixed(2)}% Bit Flip`)}
          on:mouseleave={hideTooltip} />

    <line x1="40" y1="60" x2="260" y2="80"
          stroke="lime"
          stroke-width="{epsLowerImpWidth}"
          on:mouseenter={(e)=>showTooltip(e, `${(epsLowerImp*100).toFixed(2)}% Lower Erase`)}
          on:mousemove={(e)=>showTooltip(e, `${(epsLowerImp*100).toFixed(2)}% Lower Erase`)}
          on:mouseleave={hideTooltip} />

    <line x1="40" y1="60" x2="260" y2="120"
          stroke="limegreen"
          stroke-width="{epsUpperImpWidth}"
          on:mouseenter={(e)=>showTooltip(e, `${(epsUpperImp*100).toFixed(2)}% Upper Erase`)}
          on:mousemove={(e)=>showTooltip(e, `${(epsUpperImp*100).toFixed(2)}% Upper Erase`)}
          on:mouseleave={hideTooltip} />

    <line x1="40" y1="140" x2="260" y2="160"
          stroke="red"
          stroke-width="{pcImpWidth}"
          on:mouseenter={(e)=>showTooltip(e, `${(pcImp*100).toFixed(2)}% Correct`)}
          on:mousemove={(e)=>showTooltip(e, `${(pcImp*100).toFixed(2)}% Correct`)}
          on:mouseleave={hideTooltip} />

    <line x1="40" y1="140" x2="260" y2="40"
          stroke="magenta"
          stroke-width="{peImpWidth}"
          on:mouseenter={(e)=>showTooltip(e, `${(peImp*100).toFixed(2)}% Bit Flip`)}
          on:mousemove={(e)=>showTooltip(e, `${(peImp*100).toFixed(2)}% Bit Flip`)}
          on:mouseleave={hideTooltip} />

    <line x1="40" y1="140" x2="260" y2="80"
          stroke="lime"
          stroke-width="{epsLowerImpWidth}"
          on:mouseenter={(e)=>showTooltip(e, `${(epsLowerImp*100).toFixed(2)}% Lower Erase`)}
          on:mousemove={(e)=>showTooltip(e, `${(epsLowerImp*100).toFixed(2)}% Lower Erase`)}
          on:mouseleave={hideTooltip} />

    <line x1="40" y1="140" x2="260" y2="120"
          stroke="limegreen"
          stroke-width="{epsUpperImpWidth}"
          on:mouseenter={(e)=>showTooltip(e, `${(epsUpperImp*100).toFixed(2)}% Upper Erase`)}
          on:mousemove={(e)=>showTooltip(e, `${(epsUpperImp*100).toFixed(2)}% Upper Erase`)}
          on:mouseleave={hideTooltip} />

    <text x="160" y="190" text-anchor="middle" fill="#FFD700" font-size="8">
      (pc + pe + εL + εU ≈ 100% per input)
    </text>
  </svg>
</div>


    
    </div>
  </div>
  

<h1>Error Correction Codes Analysis</h1>
{#if mode !== "impulsive"}
<div class="bch-section">
  <div class="bch-toggle-container">
    <label class="toggle-switch">
      <input type="checkbox" bind:checked={showBCH}>
      <span class="toggle-slider"></span>
    </label>
    <span>BCH Code Error Correction Analysis</span>
  </div>
  {#if showBCH}
    <div class="fade-in">
      <!-- BCH Parameter Controls -->
       <h1 style="font-size: 2em;">BCH Decoding:</h1>
      <div class="bch-controls">
        <div class="bch-parameter-group">
          <h3>Galois Field Parameter</h3>
          <div class="parameter-control">
            <label>
              m (Field size = 2^m):
              <input type="number" min="1" max="10" bind:value={bchM} on:input={validateBCHM}>
            </label>
            <div class="slider-wrapper">
              <input type="range" min="1" max="10" bind:value={bchM} on:input={updateBCHParametersWithGraph}>
            </div>
          </div>
        </div>

        <div class="bch-parameter-group">
          <h3>Error Correction Capability</h3>
          <div class="parameter-control">
            <label>
              t (Correctable errors):
              <input type="number" min="0" max="20" bind:value={bchT} on:input={validateBCHT}>
            </label>
            <div class="slider-wrapper">
              <input type="range" min="0" max="20" bind:value={bchT} on:input={updateBCHParametersWithGraph}>
            </div>
            
          </div>
        
        </div>
          
      </div>
      {#if bchK <= 0}
              <div class="warning-text">
                🛑 Warning: k ≤ 0. Reduce t or increase m.
              </div>
            {/if}

      <div class="bch-formula-section">
        
        
        <!-- General Formula -->
        <div class="formula-display">
          <div><h2 style="font-size: 1.5em;">General Formula:</h2></div>
          <div class="formula-content" style="margin-top: 1rem;">
            <div><strong>Pr[Success]</strong> = Σ<sub class="formula-subscript">2e + s ≤ <strong>d - 1</strong></sub> 
              (<strong>n</strong> choose e, s, <strong>n - e - s</strong>) × 
              <strong>p<sup>e</sup></strong> × 
              <strong>ε<sup>s</sup></strong> × 
              <strong>(1 - p - ε)<sup>n - e - s</sup></strong>
            </div>
          </div>
          <div class="formula-description">
            <span><strong>n</strong> = block length</span>
            <span><strong>e</strong> = errors</span>
            <span><strong>s</strong> = erasures</span>
            <span><strong>d</strong> = min distance</span>
            <span><strong>p</strong> = error prob</span>
            <span><strong>ε</strong> = erasure prob</span>
          </div>

        </div>
        
        <!-- Dynamic Formula with Current Values -->
        <div class="dynamic-formula-display">
          <div><h2 style="font-size: 1.5em;">Dynamic Formula (Current Values):</h2></div>
          <div class="formula-content">
            <div>
      <strong>BCH(<span class="dynamic">{bchN}</span>, <span class="dynamic">{bchK}</span>)</strong> with 
      <strong>d = <span class="dynamic">{bchD}</span></strong>:
    </div> <br/>
            <div class="formula-values">
              <div><strong>Pr[Success]</strong> = Σ<sub class="formula-subscript">2e + s ≤ <span class="dynamic">{bchD - 1}</span></sub></div>
              <div class="indent">
                × (<span class="dynamic">{bchN}</span> choose e, s, <span class="dynamic">{bchN}-e-s</span>) × 
                <span class="error-value"><strong>{errorProbability.toFixed(4)}</strong></span><sup>e</sup> × 
                <span class="erasure-value"><strong>{erasureProbability.toFixed(4)}</strong></span><sup>s</sup> × 
                <span class="correct-value"><strong>{(1-errorProbability-erasureProbability).toFixed(4)}</strong></span><sup><span class="dynamic">{bchN}-e-s</span></sup>
              </div>
            </div>
            <div class="formula-constraint">
              <strong>⚠️ Constraint:</strong> 2e + s ≤ {bchD-1} (can correct up to {Math.floor((bchD-1)/2)} errors + erasures)
            </div>
          </div>
        </div>
    </div>

      <!-- Calculated BCH Parameters -->
      <div class="calculated-values">
        <div class="calculated-value">
          <div class="label">Block Length</div>
          <div class="value">{bchN || 0}</div>
        </div>
        <div class="calculated-value">
          <div class="label">Information Bits</div>
          <div class="value">{bchK || 0}</div>
        </div>
        <div class="calculated-value">
          <div class="label">Min Distance</div>
          <div class="value">{bchD || 0}</div>
        </div>
        <div class="calculated-value">
          <div class="label">Code Rate</div>
          <div class="value">{bchRate ? bchRate.toFixed(3) : '0.000'}</div>
        </div>
      </div>

      <!-- BCH Performance Summary -->
      <div class="bch-performance-summary">
        <h2 style="font-size: 1.5em;">Current BCH Performance</h2>
        <div class="performance-metric">
          <span class="metric-label">BCH Decoding Success Rate:</span>
          <span class="metric-value">{(bchSuccessRate * 100).toFixed(2)}%</span>
        </div>
        <div class="performance-metric">
          <span class="metric-label">BCH Decoding Error Rate:</span>
          <span class="metric-value">{(bchErrorRate * 100).toFixed(2)}%</span>
        </div>
        <div class="performance-metric">
          <span class="metric-label">Information Rate (R):</span>
          <span class="metric-value">{bchRate ? bchRate.toFixed(3) : '0.000'} bits/symbol</span>
        </div>
        <div class="performance-metric">
          <span class="metric-label">Effective Capacity with BCH:</span>
          <span class="metric-value">{bchEffectiveCapacity.toFixed(3)} bits/symbol</span>
        </div>
        <div class="performance-metric">
          <span class="metric-label">Channel p (Error Rate):</span>
          <span class="metric-value">{errorProbability.toFixed(3)}</span>
        </div>
        <div class="performance-metric">
          <span class="metric-label">Channel ε (Erasure Rate):</span>
          <span class="metric-value">{erasureProbability.toFixed(3)}</span>
        </div>
      </div>

      <!-- BCH Graph Mode Toggle -->
      <div class="bch-mode-toggle" style="margin-top: 20px;">
        <span class="bch-mode-label {bchGraphMode === 'success' ? 'active' : 'inactive'}" 
              data-mode="success"
              on:click={() => {bchGraphMode = 'success'; debouncedBCHGraphUpdate();}}>
          Success Rate
        </span>
        
        <span class="bch-mode-label {bchGraphMode === 'error' ? 'active' : 'inactive'}"
              data-mode="error"
              on:click={() => {bchGraphMode = 'error'; debouncedBCHGraphUpdate();}}>
          Error Rate
        </span>
        
        <span class="bch-mode-label {bchGraphMode === 'capacity' ? 'active' : 'inactive'}"
              data-mode="capacity"
              on:click={() => {bchGraphMode = 'capacity'; debouncedBCHGraphUpdate();}}>
          Effective Capacity
        </span>
      </div>

      <!-- BCH Graph Container -->
      <div class="bch-graph-container" style="width: 400px; height: 300px; margin-top: 20px;">
  <svg viewBox="0 0 300 300" preserveAspectRatio="xMidYMid meet">
    <defs>
      <!-- BCH curve gradient -->
      <linearGradient id="bchCurveGradient" x1="0" y1="0" x2="250" y2="0" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="{getBCHGraphColor(bchGraphMode)}"/>
        <stop offset="50%" stop-color="{getBCHGraphColor(bchGraphMode)}"/>
        <stop offset="100%" stop-color="{getBCHGraphColor(bchGraphMode)}"/>
      </linearGradient>
    </defs>
          
    <!-- Title -->
    <text x="150" y="20" text-anchor="middle" fill="white" font-size="12" font-weight="bold">
      BCH({bchN}, {bchK}) vs τ
    </text>
    
    <!-- Axes -->
    <line x1="50" y1="170" x2="250" y2="170" stroke="white" stroke-width="1"/>
    <line x1="50" y1="50" x2="50" y2="170" stroke="white" stroke-width="1"/>
    
    <!-- REACTIVE X-axis labels (τ values based on bchGraphXMax) -->
    <text x="50" y="185" text-anchor="middle" fill="white" font-size="8">0</text>
    <text x="100" y="185" text-anchor="middle" fill="white" font-size="8">{(bchGraphXMax * 0.25).toFixed(1)}</text>
    <text x="150" y="185" text-anchor="middle" fill="white" font-size="8">{(bchGraphXMax * 0.5).toFixed(1)}</text>
    <text x="200" y="185" text-anchor="middle" fill="white" font-size="8">{(bchGraphXMax * 0.75).toFixed(1)}</text>
    <text x="250" y="185" text-anchor="middle" fill="white" font-size="8">{bchGraphXMax.toFixed(1)}</text>

    <text x="150" y="198" text-anchor="middle" fill="white" font-size="10">
      Threshold τ (tau)
    </text>
    
    <!-- Y-axis labels (dynamic based on mode) -->
    {#if bchGraphMode === 'capacity'}
      <text x="45" y="175" text-anchor="end" fill="white" font-size="8">0.00</text>
      <text x="45" y="140" text-anchor="end" fill="white" font-size="8">{(bchGraphData.maxEffectiveCapacity * 0.25).toFixed(2)}</text>
      <text x="45" y="110" text-anchor="end" fill="white" font-size="8">{(bchGraphData.maxEffectiveCapacity * 0.5).toFixed(2)}</text>
      <text x="45" y="80" text-anchor="end" fill="white" font-size="8">{(bchGraphData.maxEffectiveCapacity * 0.75).toFixed(2)}</text>
      <text x="45" y="55" text-anchor="end" fill="white" font-size="8">{bchGraphData.maxEffectiveCapacity.toFixed(2)}</text>
    {:else if bchGraphMode === 'error'}
      <text x="45" y="175" text-anchor="end" fill="white" font-size="8">0%</text>
      <text x="45" y="140" text-anchor="end" fill="white" font-size="8">{(bchGraphData.maxErrorRate * 25).toFixed(0)}%</text>
      <text x="45" y="110" text-anchor="end" fill="white" font-size="8">{(bchGraphData.maxErrorRate * 50).toFixed(0)}%</text>
      <text x="45" y="80" text-anchor="end" fill="white" font-size="8">{(bchGraphData.maxErrorRate * 75).toFixed(0)}%</text>
      <text x="45" y="55" text-anchor="end" fill="white" font-size="8">{(bchGraphData.maxErrorRate * 100).toFixed(0)}%</text>
    {:else}
      <!-- Success mode uses maxSuccessRate -->
      <text x="45" y="175" text-anchor="end" fill="white" font-size="8">0%</text>
      <text x="45" y="140" text-anchor="end" fill="white" font-size="8">{(bchGraphData.maxSuccessRate * 25).toFixed(0)}%</text>
      <text x="45" y="110" text-anchor="end" fill="white" font-size="8">{(bchGraphData.maxSuccessRate * 50).toFixed(0)}%</text>
      <text x="45" y="80" text-anchor="end" fill="white" font-size="8">{(bchGraphData.maxSuccessRate * 75).toFixed(0)}%</text>
      <text x="45" y="55" text-anchor="end" fill="white" font-size="8">{(bchGraphData.maxSuccessRate * 100).toFixed(0)}%</text>
    {/if}

    <!-- Y-axis title (rotated) with mode-specific color -->
    <text x="25" y="110" text-anchor="middle" fill="{getBCHGraphColor(bchGraphMode)}" font-size="10" 
          transform="rotate(-90 25 110)">
      {bchGraphMode === 'success' ? 'Success Rate (%)' : 
       bchGraphMode === 'error' ? 'Error Rate (%)' : 
       'Effective Capacity'}
    </text>
    
    <!-- Grid lines -->
    {#each [0.25, 0.5, 0.75] as gridValue}
      <line x1="{50 + gridValue * 200}" y1="50" x2="{50 + gridValue * 200}" y2="170" 
            stroke="rgba(255,255,255,0.1)" stroke-width="0.5"/>
      <line x1="50" y1="{170 - gridValue * 120}" x2="250" y2="{170 - gridValue * 120}" 
            stroke="rgba(255,255,255,0.1)" stroke-width="0.5"/>
    {/each}
    
    <!-- BCH curve based on selected mode -->
    {#if bchGraphMode === 'success' && bchSuccessPoints.length > 0}
      <path d="{generateCatmullRomPath(bchSuccessPoints)}" 
            stroke="{getBCHGraphColor('success')}" 
            stroke-width="3" 
            stroke-linecap="round"
            stroke-linejoin="round"
            fill="none"/>
    {:else if bchGraphMode === 'error' && bchErrorPoints.length > 0}
      <path d="{generateCatmullRomPath(bchErrorPoints)}" 
            stroke="{getBCHGraphColor('error')}" 
            stroke-width="3" 
            stroke-linecap="round"
            stroke-linejoin="round"
            fill="none"/>
    {:else if bchGraphMode === 'capacity' && bchCapacityPoints.length > 0}
      <path d="{generateCatmullRomPath(bchCapacityPoints)}" 
            stroke="{getBCHGraphColor('capacity')}" 
            stroke-width="3" 
            stroke-linecap="round"
            stroke-linejoin="round"
            fill="none"/>
    {/if}

    <!-- NEW: Min/Max Points (White Circles) based on current mode -->
    {#if getBCHMinMaxPoints(bchGraphMode).min}
      <circle cx="{getBCHMinMaxPoints(bchGraphMode).min.x}" cy="{getBCHMinMaxPoints(bchGraphMode).min.y}" r="5" 
              fill="none" stroke="white" stroke-width="2"
              on:mouseenter={(e) => showTooltip(e, `Min ${bchGraphMode}: ${bchGraphMode === 'capacity' ? getBCHMinMaxPoints(bchGraphMode).min.value.toFixed(3) : (getBCHMinMaxPoints(bchGraphMode).min.value * 100).toFixed(1) + '%'} at τ=${getBCHMinMaxPoints(bchGraphMode).min.tau.toFixed(2)}`)}
              on:mousemove={(e) => showTooltip(e, `Min ${bchGraphMode}: ${bchGraphMode === 'capacity' ? getBCHMinMaxPoints(bchGraphMode).min.value.toFixed(3) : (getBCHMinMaxPoints(bchGraphMode).min.value * 100).toFixed(1) + '%'} at τ=${getBCHMinMaxPoints(bchGraphMode).min.tau.toFixed(2)}`)}
              on:mouseleave={hideTooltip}/>
    {/if}

    {#if getBCHMinMaxPoints(bchGraphMode).max}
      <circle cx="{getBCHMinMaxPoints(bchGraphMode).max.x}" cy="{getBCHMinMaxPoints(bchGraphMode).max.y}" r="5" 
              fill="none" stroke="white" stroke-width="2"
              on:mouseenter={(e) => showTooltip(e, `Max ${bchGraphMode}: ${bchGraphMode === 'capacity' ? getBCHMinMaxPoints(bchGraphMode).max.value.toFixed(3) : (getBCHMinMaxPoints(bchGraphMode).max.value * 100).toFixed(1) + '%'} at τ=${getBCHMinMaxPoints(bchGraphMode).max.tau.toFixed(2)}`)}
              on:mousemove={(e) => showTooltip(e, `Max ${bchGraphMode}: ${bchGraphMode === 'capacity' ? getBCHMinMaxPoints(bchGraphMode).max.value.toFixed(3) : (getBCHMinMaxPoints(bchGraphMode).max.value * 100).toFixed(1) + '%'} at τ=${getBCHMinMaxPoints(bchGraphMode).max.tau.toFixed(2)}`)}
              on:mouseleave={hideTooltip}/>
    {/if}

    <!-- Current operating point -->
    {#if bchOperatingPoints[bchGraphMode]}
      <circle cx="{bchOperatingPoints[bchGraphMode].x}" cy="{bchOperatingPoints[bchGraphMode].y}" r="4" 
              fill="{getBCHGraphColor(bchGraphMode)}" 
              stroke="{getBCHGraphColor(bchGraphMode)}" 
              stroke-width="1"
              on:mouseenter={(e) => showTooltip(e, `Current: τ=${threshold.toFixed(2)}, ${bchGraphMode}=${bchGraphMode === 'capacity' ? getCurrentBCHValue(bchGraphMode).toFixed(3) : (getCurrentBCHValue(bchGraphMode) * 100).toFixed(1) + '%'}`)}
              on:mousemove={(e) => showTooltip(e, `Current: τ=${threshold.toFixed(2)}, ${bchGraphMode}=${bchGraphMode === 'capacity' ? getCurrentBCHValue(bchGraphMode).toFixed(3) : (getCurrentBCHValue(bchGraphMode) * 100).toFixed(1) + '%'}`)}
              on:mouseleave={hideTooltip}/>
    {/if}

    <!-- Current values display -->
    <text
      x="150"
      y="45"
      text-anchor="middle"
      font-size="9.5"
      font-weight="bold"
      fill="{currentXAxis === 'tau' ? 'url(#tauTextGradient)' : 'url(#alphaTextGradient)'}"
    >
      Current: {currentXAxis}={currentXAxis === 'tau' ? threshold.toFixed(2) : alphaThreshold.toFixed(2)}, C={impulsiveCapacityOperatingPoint?.capacity ? impulsiveCapacityOperatingPoint.capacity.toFixed(2) : '0.00'}
    </text>

    <!-- Info text with reactive X-axis information -->
    <text x="150" y="210" text-anchor="middle" fill="white" font-size="8">
        (Hover ball for current values and white circles for min/max!)
    </text>
    <text x="150" y="220" text-anchor="middle" fill="white" font-size="8">
        BCH({bchN}, {bchK}) - Rate: {bchRate.toFixed(3)}
    </text>
    <text x="150" y="230" text-anchor="middle" fill="orange" font-size="8">
        X-axis: 0 to {bchGraphXMax.toFixed(1)} (auto-scaled from base {bchBaseXMax.toFixed(1)})
    </text>

   <!-- Visual indicator when range is expanded beyond base -->
      {#if impulsiveCapacityFinalXMax > impulsiveCapacityBaseXMax * 1.1}
        <text x="150" y="240" text-anchor="middle" fill="#FFD700" font-size="7">
          ⚡ Range expanded for {currentXAxis === 'tau' ? 'τ' : 'α'} visibility
        </text>
      {/if}
  </svg>
</div>
    </div>
  {/if}
</div>
{:else}
  <!-- IMPULSIVE BCH SECTION -->
  <div class="impulsive-bch-section">
    <div class="bch-toggle-container">
      <label class="toggle-switch">
        <input type="checkbox" bind:checked={showImpulsiveBCH}>
        <span class="toggle-slider"></span>
      </label>
      <span>Impulsive BCH Code Error Correction Analysis</span>
    </div>
    
    {#if showImpulsiveBCH}
      <div class="fade-in">
        <!-- Impulsive BCH Parameter Controls -->
        <h1 style="font-size: 2em;">Impulsive BCH Decoding:</h1>
        <div class="bch-controls">
          <div class="bch-parameter-group">
            <h3>Galois Field Parameter</h3>
            <div class="parameter-control">
              <label>
                m (Field size = 2^m):
                <input type="number" min="1" max="10" bind:value={impulsiveBchM} on:input={validateImpulsiveBCHM}>
              </label>
              <div class="slider-wrapper">
                <input type="range" min="1" max="10" bind:value={impulsiveBchM} on:input={updateImpulsiveBCHParametersWithGraph}>
              </div>
            </div>
          </div>

          <div class="bch-parameter-group">
            <h3>Error Correction Capability</h3>
            <div class="parameter-control">
              <label>
                t (Correctable errors):
                <input type="number" min="0" max="20" bind:value={impulsiveBchT} on:input={validateImpulsiveBCHT}>
              </label>
              <div class="slider-wrapper">
                <input type="range" min="0" max="20" bind:value={impulsiveBchT} on:input={updateImpulsiveBCHParametersWithGraph}>
              </div>
            </div>
          </div>

          <div class="bch-parameter-group">
            <h3>Impulsive Channel Policy</h3>
            <div class="policy-control">
              <label class="radio-label">
                <input type="radio" bind:group={impulsiveBchPolicy} value="with_upper" on:change={() => debouncedImpulsiveBCHGraphUpdate()}>
                <span>With Upper Erasures (α-based)</span>
              </label>
              <br/>
              <label class="radio-label">
                <input type="radio" bind:group={impulsiveBchPolicy} value="no_upper" on:change={() => debouncedImpulsiveBCHGraphUpdate()}>
                <span>No Upper Erasures (τ-only)</span>
              </label>
            </div>
          </div>
        </div>
        
        {#if impulsiveBchK <= 0}
          <div class="warning-text">
            🛑 Warning: k ≤ 0. Reduce t or increase m.
          </div>
        {/if}

        <!-- Impulsive BCH Formula Section -->
        <div class="bch-formula-section">
          <!-- General Formula -->
          <div class="formula-display">
            <div><h2 style="font-size: 1.5em;">Impulsive Channel Formula:</h2></div>
            <div class="formula-content" style="margin-top: 1rem;">
              <div><strong>Pr[Success]</strong> = Σ<sub class="formula-subscript">2e + s ≤ <strong>d - 1</strong></sub> 
                (<strong>n</strong> choose e, s, <strong>n - e - s</strong>) × 
                <strong>p<sub>imp</sub><sup>e</sup></strong> × 
                <strong>ε<sub>imp</sub><sup>s</sup></strong> × 
                <strong>(1 - p<sub>imp</sub> - ε<sub>imp</sub>)<sup>n - e - s</sup></strong>
              </div>
            </div>
            <div class="formula-description">
              <span><strong>p<sub>imp</sub></strong> = impulsive error probability</span>
              <span><strong>ε<sub>imp</sub></strong> = impulsive erasure probability</span>
              <span><strong>Policy:</strong> {impulsiveBchPolicy === 'with_upper' ? 'With Upper Erasures' : 'No Upper Erasures'}</span>
            </div>
          </div>
          
          <!-- Dynamic Formula with Current Values -->
          <div class="dynamic-formula-display">
            <div><h2 style="font-size: 1.5em;">Dynamic Formula (Current Impulsive Values):</h2></div>
            <div class="formula-content">
              <div>
                <strong>BCH(<span class="dynamic">{impulsiveBchN}</span>, <span class="dynamic">{impulsiveBchK}</span>)</strong> with 
                <strong>d = <span class="dynamic">{impulsiveBchD}</span></strong>:
              </div> <br/>
              <div class="formula-values">
                <div><strong>Pr[Success]</strong> = Σ<sub class="formula-subscript">2e + s ≤ <span class="dynamic">{impulsiveBchD - 1}</span></sub></div>
                <div class="indent">
                  × (<span class="dynamic">{impulsiveBchN}</span> choose e, s, <span class="dynamic">{impulsiveBchN}-e-s</span>) × 
                  <span class="error-value"><strong>{peImp.toFixed(4)}</strong></span><sup>e</sup> × 
                  <span class="erasure-value"><strong>{(impulsiveBchPolicy === 'with_upper' ? epsLowerImp + epsUpperImp : epsLowerImp).toFixed(4)}</strong></span><sup>s</sup> × 
                  <span class="correct-value"><strong>{pcImp.toFixed(4)}</strong></span><sup><span class="dynamic">{impulsiveBchN}-e-s</span></sup>
                </div>
              </div>
              <div class="formula-constraint">
                <strong>⚠️ Constraint:</strong> 2e + s ≤ {impulsiveBchD-1} (can correct up to {Math.floor((impulsiveBchD-1)/2)} errors + erasures)
              </div>
              <div class="impulsive-params">
                <strong>Impulsive Parameters:</strong> q={q.toFixed(3)}, k={impulsiveK.toFixed(1)}, τ={threshold.toFixed(2)}, α={alphaThreshold.toFixed(2)}
              </div>
            </div>
          </div>
        </div>

        <!-- Calculated Impulsive BCH Parameters -->
        <div class="calculated-values">
          <div class="calculated-value">
            <div class="label">Block Length</div>
            <div class="value">{impulsiveBchN || 0}</div>
          </div>
          <div class="calculated-value">
            <div class="label">Information Bits</div>
            <div class="value">{impulsiveBchK || 0}</div>
          </div>
          <div class="calculated-value">
            <div class="label">Min Distance</div>
            <div class="value">{impulsiveBchD || 0}</div>
          </div>
          <div class="calculated-value">
            <div class="label">Code Rate</div>
            <div class="value">{impulsiveBchRate ? impulsiveBchRate.toFixed(3) : '0.000'}</div>
          </div>
        </div>

        <!-- Impulsive BCH Performance Summary -->
        <div class="impulsive-bch-performance-summary">
          <h2 style="font-size: 1.5em;">Current Impulsive BCH Performance</h2>
          <div class="performance-metric">
            <span class="metric-label">Impulsive BCH Success Rate:</span>
            <span class="metric-value">{(impulsiveBchSuccessRate * 100).toFixed(2)}%</span>
          </div>
          <div class="performance-metric">
            <span class="metric-label">Impulsive BCH Error Rate:</span>
            <span class="metric-value">{(impulsiveBchErrorRate * 100).toFixed(2)}%</span>
          </div>
          <div class="performance-metric">
            <span class="metric-label">Information Rate (R):</span>
            <span class="metric-value">{impulsiveBchRate ? impulsiveBchRate.toFixed(3) : '0.000'} bits/symbol</span>
          </div>
          <div class="performance-metric">
            <span class="metric-label">Effective Capacity with Impulsive BCH:</span>
            <span class="metric-value">{impulsiveBchEffectiveCapacity.toFixed(3)} bits/symbol</span>
          </div>
          <div class="performance-metric">
            <span class="metric-label">Channel p<sub>imp</sub> (Impulsive Error Rate):</span>
            <span class="metric-value">{peImp.toFixed(4)}</span>
          </div>
          <div class="performance-metric">
            <span class="metric-label">Channel ε<sub>imp</sub> (Impulsive Erasure Rate):</span>
            <span class="metric-value">{(impulsiveBchPolicy === 'with_upper' ? epsLowerImp + epsUpperImp : epsLowerImp).toFixed(4)}</span>
          </div>
          <div class="performance-metric">
            <span class="metric-label">Policy:</span>
            <span class="metric-value">{impulsiveBchPolicy === 'with_upper' ? 'With Upper Erasures' : 'No Upper Erasures'}</span>
          </div>
        </div>

        <!-- Impulsive BCH Graph Mode Toggle -->
        <div class="bch-mode-toggle" style="margin-top: 20px;">
          <span class="bch-mode-label {impulsiveBchGraphMode === 'success' ? 'active' : 'inactive'}" 
                data-mode="success"
                on:click={() => {impulsiveBchGraphMode = 'success'; debouncedImpulsiveBCHGraphUpdate();}}>
            Success Rate
          </span>
          
          <span class="bch-mode-label {impulsiveBchGraphMode === 'error' ? 'active' : 'inactive'}"
                data-mode="error"
                on:click={() => {impulsiveBchGraphMode = 'error'; debouncedImpulsiveBCHGraphUpdate();}}>
            Error Rate
          </span>
          
          <span class="bch-mode-label {impulsiveBchGraphMode === 'capacity' ? 'active' : 'inactive'}"
                data-mode="capacity"
                on:click={() => {impulsiveBchGraphMode = 'capacity'; debouncedImpulsiveBCHGraphUpdate();}}>
            Effective Capacity
          </span>
        </div>

        <!-- Impulsive BCH Graph Container -->
        <div class="impulsive-bch-graph-container" style="width: 400px; height: 300px; margin-top: 20px;">
          <svg viewBox="0 0 300 300" preserveAspectRatio="xMidYMid meet">
            <defs>
              <!-- Impulsive BCH curve gradient -->
              <linearGradient id="impulsiveBchCurveGradient" x1="0" y1="0" x2="250" y2="0" gradientUnits="userSpaceOnUse">
                <stop offset="0%" stop-color="{getImpulsiveBCHGraphColor(impulsiveBchGraphMode)}"/>
                <stop offset="50%" stop-color="{getImpulsiveBCHGraphColor(impulsiveBchGraphMode)}"/>
                <stop offset="100%" stop-color="{getImpulsiveBCHGraphColor(impulsiveBchGraphMode)}"/>
              </linearGradient>
            </defs>
                
            <!-- Title -->
            <text x="150" y="20" text-anchor="middle" fill="white" font-size="12" font-weight="bold">
              Impulsive BCH({impulsiveBchN}, {impulsiveBchK}) vs τ
            </text>
            
            <!-- Axes -->
            <line x1="50" y1="170" x2="250" y2="170" stroke="white" stroke-width="1"/>
            <line x1="50" y1="50" x2="50" y2="170" stroke="white" stroke-width="1"/>
            
            <!-- X-axis labels (τ values based on impulsiveBchGraphXMax) -->
            <text x="50" y="185" text-anchor="middle" fill="white" font-size="8">0</text>
            <text x="100" y="185" text-anchor="middle" fill="white" font-size="8">{(impulsiveBchGraphXMax * 0.25).toFixed(1)}</text>
            <text x="150" y="185" text-anchor="middle" fill="white" font-size="8">{(impulsiveBchGraphXMax * 0.5).toFixed(1)}</text>
            <text x="200" y="185" text-anchor="middle" fill="white" font-size="8">{(impulsiveBchGraphXMax * 0.75).toFixed(1)}</text>
            <text x="250" y="185" text-anchor="middle" fill="white" font-size="8">{impulsiveBchGraphXMax.toFixed(1)}</text>

            <text x="150" y="198" text-anchor="middle" fill="white" font-size="10">
              Threshold τ (tau)
            </text>
            
            <!-- Y-axis labels (dynamic based on mode) -->
            {#if impulsiveBchGraphMode === 'capacity'}
              <text x="45" y="175" text-anchor="end" fill="white" font-size="8">0.00</text>
              <text x="45" y="140" text-anchor="end" fill="white" font-size="8">{(impulsiveBchGraphData.maxEffectiveCapacity * 0.25).toFixed(2)}</text>
              <text x="45" y="110" text-anchor="end" fill="white" font-size="8">{(impulsiveBchGraphData.maxEffectiveCapacity * 0.5).toFixed(2)}</text>
              <text x="45" y="80" text-anchor="end" fill="white" font-size="8">{(impulsiveBchGraphData.maxEffectiveCapacity * 0.75).toFixed(2)}</text>
              <text x="45" y="55" text-anchor="end" fill="white" font-size="8">{impulsiveBchGraphData.maxEffectiveCapacity.toFixed(2)}</text>
            {:else if impulsiveBchGraphMode === 'error'}
              <text x="45" y="175" text-anchor="end" fill="white" font-size="8">0%</text>
              <text x="45" y="140" text-anchor="end" fill="white" font-size="8">{(impulsiveBchGraphData.maxErrorRate * 25).toFixed(0)}%</text>
              <text x="45" y="110" text-anchor="end" fill="white" font-size="8">{(impulsiveBchGraphData.maxErrorRate * 50).toFixed(0)}%</text>
              <text x="45" y="80" text-anchor="end" fill="white" font-size="8">{(impulsiveBchGraphData.maxErrorRate * 75).toFixed(0)}%</text>
              <text x="45" y="55" text-anchor="end" fill="white" font-size="8">{(impulsiveBchGraphData.maxErrorRate * 100).toFixed(0)}%</text>
            {:else}
              <text x="45" y="175" text-anchor="end" fill="white" font-size="8">0%</text>
              <text x="45" y="140" text-anchor="end" fill="white" font-size="8">{(impulsiveBchGraphData.maxSuccessRate * 25).toFixed(0)}%</text>
              <text x="45" y="110" text-anchor="end" fill="white" font-size="8">{(impulsiveBchGraphData.maxSuccessRate * 50).toFixed(0)}%</text>
              <text x="45" y="80" text-anchor="end" fill="white" font-size="8">{(impulsiveBchGraphData.maxSuccessRate * 75).toFixed(0)}%</text>
              <text x="45" y="55" text-anchor="end" fill="white" font-size="8">{(impulsiveBchGraphData.maxSuccessRate * 100).toFixed(0)}%</text>
            {/if}

            <!-- Y-axis title (rotated) with mode-specific color -->
            <text x="25" y="110" text-anchor="middle" fill="{getImpulsiveBCHGraphColor(impulsiveBchGraphMode)}" font-size="10" 
                  transform="rotate(-90 25 110)">
              {impulsiveBchGraphMode === 'success' ? 'Success Rate (%)' : 
               impulsiveBchGraphMode === 'error' ? 'Error Rate (%)' : 
               'Effective Capacity'}
            </text>
            
            <!-- Grid lines -->
            {#each [0.25, 0.5, 0.75] as gridValue}
              <line x1="{50 + gridValue * 200}" y1="50" x2="{50 + gridValue * 200}" y2="170" 
                    stroke="rgba(255,255,255,0.1)" stroke-width="0.5"/>
              <line x1="50" y1="{170 - gridValue * 120}" x2="250" y2="{170 - gridValue * 120}" 
                    stroke="rgba(255,255,255,0.1)" stroke-width="0.5"/>
            {/each}
            
            <!-- Impulsive BCH curve based on selected mode -->
            {#if impulsiveBchGraphMode === 'success' && impulsiveBchSuccessPoints.length > 0}
              <path d="{generateCatmullRomPath(impulsiveBchSuccessPoints)}" 
                    stroke="{getImpulsiveBCHGraphColor('success')}" 
                    stroke-width="3" 
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    fill="none"/>
            {:else if impulsiveBchGraphMode === 'error' && impulsiveBchErrorPoints.length > 0}
              <path d="{generateCatmullRomPath(impulsiveBchErrorPoints)}" 
                    stroke="{getImpulsiveBCHGraphColor('error')}" 
                    stroke-width="3" 
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    fill="none"/>
            {:else if impulsiveBchGraphMode === 'capacity' && impulsiveBchCapacityPoints.length > 0}
              <path d="{generateCatmullRomPath(impulsiveBchCapacityPoints)}" 
                    stroke="{getImpulsiveBCHGraphColor('capacity')}" 
                    stroke-width="3" 
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    fill="none"/>
            {/if}

            <!-- Min/Max Points based on current mode -->
            {#if getImpulsiveBCHMinMaxPoints(impulsiveBchGraphMode).min}
              <circle cx="{getImpulsiveBCHMinMaxPoints(impulsiveBchGraphMode).min.x}" 
                      cy="{getImpulsiveBCHMinMaxPoints(impulsiveBchGraphMode).min.y}" r="5" 
                      fill="none" stroke="white" stroke-width="2"
                      on:mouseenter={(e) => showTooltip(e, `Min ${impulsiveBchGraphMode}: ${impulsiveBchGraphMode === 'capacity' ? getImpulsiveBCHMinMaxPoints(impulsiveBchGraphMode).min.value.toFixed(3) : (getImpulsiveBCHMinMaxPoints(impulsiveBchGraphMode).min.value * 100).toFixed(1) + '%'} at τ=${getImpulsiveBCHMinMaxPoints(impulsiveBchGraphMode).min.tau.toFixed(2)}`)}
                      on:mousemove={(e) => showTooltip(e, `Min ${impulsiveBchGraphMode}: ${impulsiveBchGraphMode === 'capacity' ? getImpulsiveBCHMinMaxPoints(impulsiveBchGraphMode).min.value.toFixed(3) : (getImpulsiveBCHMinMaxPoints(impulsiveBchGraphMode).min.value * 100).toFixed(1) + '%'} at τ=${getImpulsiveBCHMinMaxPoints(impulsiveBchGraphMode).min.tau.toFixed(2)}`)}
                      on:mouseleave={hideTooltip}/>
            {/if}

            {#if getImpulsiveBCHMinMaxPoints(impulsiveBchGraphMode).max}
              <circle cx="{getImpulsiveBCHMinMaxPoints(impulsiveBchGraphMode).max.x}" 
                      cy="{getImpulsiveBCHMinMaxPoints(impulsiveBchGraphMode).max.y}" r="5" 
                      fill="none" stroke="white" stroke-width="2"
                      on:mouseenter={(e) => showTooltip(e, `Max ${impulsiveBchGraphMode}: ${impulsiveBchGraphMode === 'capacity' ? getImpulsiveBCHMinMaxPoints(impulsiveBchGraphMode).max.value.toFixed(3) : (getImpulsiveBCHMinMaxPoints(impulsiveBchGraphMode).max.value * 100).toFixed(1) + '%'} at τ=${getImpulsiveBCHMinMaxPoints(impulsiveBchGraphMode).max.tau.toFixed(2)}`)}
                      on:mousemove={(e) => showTooltip(e, `Max ${impulsiveBchGraphMode}: ${impulsiveBchGraphMode === 'capacity' ? getImpulsiveBCHMinMaxPoints(impulsiveBchGraphMode).max.value.toFixed(3) : (getImpulsiveBCHMinMaxPoints(impulsiveBchGraphMode).max.value * 100).toFixed(1) + '%'} at τ=${getImpulsiveBCHMinMaxPoints(impulsiveBchGraphMode).max.tau.toFixed(2)}`)}
                      on:mouseleave={hideTooltip}/>
            {/if}

            <!-- Current operating point -->
            {#if impulsiveBchOperatingPoints[impulsiveBchGraphMode]}
              <circle cx="{impulsiveBchOperatingPoints[impulsiveBchGraphMode].x}" 
                      cy="{impulsiveBchOperatingPoints[impulsiveBchGraphMode].y}" r="4" 
                      fill="{getImpulsiveBCHGraphColor(impulsiveBchGraphMode)}" 
                      stroke="{getImpulsiveBCHGraphColor(impulsiveBchGraphMode)}" 
                      stroke-width="1"
                      on:mouseenter={(e) => showTooltip(e, `Current: τ=${threshold.toFixed(2)}, ${impulsiveBchGraphMode}=${impulsiveBchGraphMode === 'capacity' ? getCurrentImpulsiveBCHValue(impulsiveBchGraphMode).toFixed(3) : (getCurrentImpulsiveBCHValue(impulsiveBchGraphMode) * 100).toFixed(1) + '%'}`)}
                      on:mousemove={(e) => showTooltip(e, `Current: τ=${threshold.toFixed(2)}, ${impulsiveBchGraphMode}=${impulsiveBchGraphMode === 'capacity' ? getCurrentImpulsiveBCHValue(impulsiveBchGraphMode).toFixed(3) : (getCurrentImpulsiveBCHValue(impulsiveBchGraphMode) * 100).toFixed(1) + '%'}`)}
                      on:mouseleave={hideTooltip}/>
            {/if}

            <!-- Current values display -->
            <text x="150" y="45" text-anchor="middle" font-size="9.5" font-weight="bold" fill="#FF6600">
              Current: τ={threshold.toFixed(2)}, {impulsiveBchGraphMode}={impulsiveBchGraphMode === 'capacity' ? getCurrentImpulsiveBCHValue(impulsiveBchGraphMode).toFixed(3) : (getCurrentImpulsiveBCHValue(impulsiveBchGraphMode) * 100).toFixed(1) + '%'}
            </text>

            <!-- Info text with reactive X-axis information -->
            <text x="150" y="210" text-anchor="middle" fill="white" font-size="8">
                (Hover ball for current values and white circles for min/max!)
            </text>
            <text x="150" y="220" text-anchor="middle" fill="white" font-size="8">
                Impulsive BCH({impulsiveBchN}, {impulsiveBchK}) - Rate: {impulsiveBchRate.toFixed(3)}
            </text>
            <text x="150" y="230" text-anchor="middle" fill="#FF6600" font-size="8">
                X-axis: 0 to {impulsiveBchGraphXMax.toFixed(1)} (auto-scaled from base {impulsiveBchBaseXMax.toFixed(1)})
            </text>
            <text x="150" y="240" text-anchor="middle" fill="#00FF26" font-size="8">
                Policy: {impulsiveBchPolicy === 'with_upper' ? 'With Upper Erasures' : 'No Upper Erasures'}
            </text>

           <!-- Visual indicator when range is expanded beyond base -->
              {#if impulsiveBchFinalXMax > impulsiveBchBaseXMax * 1.1}
                <text x="150" y="250" text-anchor="middle" fill="#FFD700" font-size="7">
                  ⚡ Range expanded for τ visibility
                </text>
              {/if}
          </svg>
        </div>
      </div>
    {/if}
  </div>
{/if}

  <div class="stats-container">
    
  
  <h1>Classification Probabilities </h1>
<div class="area-summary">
  <!-- LEFT TOTAL SECTION -->
   
  <div class="area-box">
    <h3>Total Joint Correct Probability: <span class="gradient-text correct">{mode === 'impulsive' ? (pcImp * 100).toFixed(1) : (correctProbability * 100).toFixed(1)}%</span></h3>
    <p class="blue-component">Correct Blue Constituent of Total Correct Probability: {(correctBlueComponentOfTotal * 100).toFixed(1)}%</p>
    <p class="red-component">Correct Red Constituent of Total Correct Probability: {(correctRedComponentOfTotal * 100).toFixed(1)}%</p>
    
    <h3>Total Joint Bit Flip Probability: <span class="gradient-text error">{mode === 'impulsive' ? (peImp * 100).toFixed(1) : (errorProbability * 100).toFixed(1)}%</span></h3>
    <p class="purpleblue-component">Incorrect Blue Constituent of Total Bitflip Probability: {(bitflipBlueComponentOfTotal * 100).toFixed(1)}%</p>
    <p class="purplered-component">Incorrect Red Constituent of Total Bitflip Probability: {(bitflipRedComponentOfTotal * 100).toFixed(1)}%</p>
    
    <h3>Total Joint Erasure Probability: <span class="gradient-text erasure">{mode === 'impulsive' ? ((epsLowerImp + epsUpperImp) * 100).toFixed(1) : (erasureProbability * 100).toFixed(1)}%</span></h3>
    {#if mode === 'impulsive'}
      <p class="greenblue-component">Lower Erasure (τ): {(epsLowerImp * 100).toFixed(1)}%</p>
      <p class="greenred-component">Upper Erasure (α): {(epsUpperImp * 100).toFixed(1)}%</p>
    {:else}
      <p class="greenblue-component">Erased Blue Constituent of Total Erasure Probability: {(erasureBlueComponentOfTotal * 100).toFixed(1)}%</p>
      <p class="greenred-component">Erased Red Constituent of Total Erasure Probability: {(erasureRedComponentOfTotal * 100).toFixed(1)}%</p>
    {/if}
</div>


  <!-- RIGHT PER SIGNAL SECTION -->
  <div class="area-box">
    <h3>Blue Signal:</h3>
    <p class="blue-component">Correct Amount of Blue Signal: {(correctBlueComponentOfBlue * 100).toFixed(1)}%</p>
    <p class="purpleblue-component">Incorrect Amount of Blue Signal: {(bitflipBlueComponentOfBlue * 100).toFixed(1)}%</p>
    <p class="greenblue-component">Amount of Blue Signal Erased: {(erasureBlueComponentOfBlue * 100).toFixed(1)}%</p>
    
    <h3>Red Signal:</h3>
    <p class="red-component">Correct Amount of Red Signal: {(correctRedComponentOfRed * 100).toFixed(1)}%</p>
    <p class="purplered-component">Incorrect Amount of Red Signal: {(bitflipRedComponentOfRed * 100).toFixed(1)}%</p>
    <p class="greenred-component">Amount of Red Signal Erased: {(erasureRedComponentOfRed * 100).toFixed(1)}%</p>
  </div>


</div>


    <h1>Probability Bars</h1>
    <h2>Total Probability Bar</h2>
      <div class="probability-bar">
        <div class="bar-fill">
          {#if mode === 'impulsive'}
            <div class="bar-section correct" style="width: {100 * pcImp}%" title="Correct"></div>
            <div class="bar-section erasure" style="width: {100 * (epsLowerImp + epsUpperImp)}%" title="Erasure (Lower + Upper)"></div>
            <div class="bar-section error" style="width: {100 * peImp}%" title="Bit Flip"></div>
          {:else}
            <div class="bar-section correct" style="width: {100 * correctProbability}%" title="Correct"></div>
            <div class="bar-section erasure" style="width: {100 * erasureProbability}%" title="Erasure"></div>
            <div class="bar-section error" style="width: {100 * errorProbability}%" title="Bit Flip"></div>
          {/if}
        </div>
        <div class="bar-labels">
          {#if mode === 'impulsive'}
            <div class="label-section correct">✅ Correct {Math.round(100 * pcImp)}%</div>
            <div class="label-section erasure">⚠️ Erased {Math.round(100 * (epsLowerImp + epsUpperImp))}%</div>
            <div class="label-section error">❌ Bitflip {Math.round(100 * peImp)}%</div>
          {:else}
            <div class="label-section correct">✅ Correct {Math.round(100 * correctProbability)}%</div>
            <div class="label-section erasure">⚠️ Erased {Math.round(100 * erasureProbability)}%</div>
            <div class="label-section error">❌ Bitflip {Math.round(100 * errorProbability)}%</div>
          {/if}
        </div>
      </div>

      {#if mode === 'impulsive'}
      <h2>Impulsive Mode Erasure Breakdown</h2>
        <div class="probability-bar">
          <div class="bar-fill">
            <div class="bar-section correct" style="width: {100 * pcImp}%" title="Correct"></div>
            <div class="bar-section erasure" style="width: {100 * epsLowerImp}%; background: linear-gradient(90deg, #00ff26 0%, #2ecc71 50%, #00ff26 100%);" title="Lower Erasure (τ)"></div>
            <div class="bar-section erasure" style="width: {100 * epsUpperImp}%; background: linear-gradient(90deg, #FF6600 0%, #FF8800 50%, #FF6600 100%);" title="Upper Erasure (α)"></div>
            <div class="bar-section error" style="width: {100 * peImp}%" title="Bit Flip"></div>
          </div>
          <div class="bar-labels">
            <div class="label-section correct">✅ Correct {Math.round(100 * pcImp)}%</div>
            <div class="label-section" style="color: #00ff26;">⚠️ Lower τ {Math.round(100 * epsLowerImp)}%</div>
            <div class="label-section" style="color: #FF6600;">⚠️ Upper α {Math.round(100 * epsUpperImp)}%</div>
            <div class="label-section error">❌ Bitflip {Math.round(100 * peImp)}%</div>
          </div>
        </div>
      {/if}
{#if mode === 'impulsive'}
  <h2>Impulsive Mode Signal Analysis:</h2>
  <p style="color: #FFD700; font-style: italic;">Per-signal breakdown not available in impulsive mode.</p>
  <p style="color: #FFD700; font-style: italic;">Probabilities are calculated as ensemble averages over:</p>
  <p style="color: #DDD;">• Signal values: s ∈ {-1, +1}</p>
  <p style="color: #DDD;">• Impulse states: A ∈ {0, +-kσ}</p>
  <p style="color: #DDD;">• Impulse probability: q = {(q * 100).toFixed(1)}%</p>
  <p style="color: #DDD;">• Impulse amplitude: k = {impulsiveK.toFixed(1)} (A = ±{(impulsiveK * sigma1).toFixed(2)})</p>
{:else}
    <h2>Blue Signal Bar</h2>
      <div class="probability-bar">
        <div class="bar-fill">
          <div class="bar-section correct" style="width: {100 * correctBlueComponentOfBlue}%" title="Correct Blue"></div>
          <div class="bar-section erasure" style="width: {100 * erasureBlueComponentOfBlue}%" title="Erasure Blue"></div>
          <div class="bar-section error" style="width: {100 * bitflipBlueComponentOfBlue}%" title="Bit Flip Blue"></div>
        </div>
        <div class="bar-labels">
          <div class="label-section correct">✅ Correct {Math.round(100 * correctBlueComponentOfBlue)}%</div>
          <div class="label-section erasure">⚠️ Erased {Math.round(100 * erasureBlueComponentOfBlue)}%</div>
          <div class="label-section error">❌ Bitflip {Math.round(100 * bitflipBlueComponentOfBlue)}%</div>
        </div>
      </div>

    <h2>Red Signal Bar</h2>
        <div class="probability-bar">
          <div class="bar-fill">
            <div class="bar-section correct" style="width: {100 * correctRedComponentOfRed}%" title="Correct Red"></div>
            <div class="bar-section erasure" style="width: {100 * erasureRedComponentOfRed}%" title="Erasure Red"></div>
            <div class="bar-section error" style="width: {100 * bitflipRedComponentOfRed}%" title="Bit Flip Red"></div>
          </div>
          <div class="bar-labels">
            <div class="label-section correct">✅ Correct {Math.round(100 * correctRedComponentOfRed)}%</div>
            <div class="label-section erasure">⚠️ Erased {Math.round(100 * erasureRedComponentOfRed)}%</div>
            <div class="label-section error">❌ Bitflip {Math.round(100 * bitflipRedComponentOfRed)}%</div>
          </div>
  </div>
{/if}
<h1> Area Calculations </h1> 
<div class="area-summary">
  
  <div class="area-box">
    <h2> Overlap Area: 
      <span class="gradient-text">{(blueOverlapComponent + redOverlapComponent).toFixed(2)}</span>
    </h2>
    Bit flip area (decision boundary based) for color:
    <div class="component-values">
      <span class="blue-component">Blue: {blueOverlapComponent.toFixed(2)}</span>
      <span class="red-component">Red: {redOverlapComponent.toFixed(2)}</span>
    </div>
  </div>

  <div class="area-box">
    <h2>Total Area: 
      <span class="gradient-text">{totalArea.toFixed(2)}</span>
    </h2>
    Individual curve areas (independent) for color:
      <div class="component-values">
        <span class="blue-component">Blue: {totalAreaBlue.toFixed(2)}</span>
        <span class="red-component">Red: {totalAreaRed.toFixed(2)}</span>
      </div>
  </div>

  <div class="area-box">
    <h2>Correct Area: 
      <span class="gradient-text">{correctArea.toFixed(2)}</span>
    </h2>
    Correct Area (Total Area - Overlap Area) per signal for color:
      <div class="component-values">
        <span class="blue-component">Blue: {correctAreaBlue.toFixed(2)}</span>
        <span class="red-component">Red: {correctAreaRed.toFixed(2)}</span>
      </div>
  </div>
</div>


  </div>
  <h1><strong>Explanations</strong></h1>
  <div class="explanation-box" on:scroll={handleExplanationScroll}>
  <!-- Navigation Arrows -->
  <div class="explanation-nav left" 
       style="opacity: 0;"
       on:click={() => navigateExplanation(-1)}>
    ←
  </div>
  
  <div class="explanation-nav right" 
       style="opacity: 0;"
       on:click={() => navigateExplanation(1)}>
    →
  </div>
  
  <!-- Content Area -->
  <div class="explanation-content">
    <h1 class="explanation-title">Main Graph</h1>
    <div class="explanation-body">
      <!-- Content will be populated by JavaScript -->
    </div>
  </div>
  
  <!-- Dot Navigation -->
  <div class="explanation-dots">
    {#each explanationContent as content, index}
      <div class="explanation-dot {index === currentExplanationIndex ? 'active' : ''}"
           on:click={() => goToExplanation(index)}></div>
    {/each}
  </div>
</div>

<div class="floating-help-button" on:click={scrollToExplanations} title="Help & Explanations">
  ?
</div>

<div class="acknowledgement-section">
      <!-- Author and Title -->
        <h2 class="author-name">Made By Julio Contreras</h2>
        <p class="author-title">Electrical and Computer Engineer</p>

        <!-- Social Media Links with SVGs -->
        <div class="social-links">
            <a href="https://www.linkedin.com/in/juliooocon/" target="_blank" rel="noopener noreferrer" aria-label="LinkedIn Profile">
                <!-- LinkedIn SVG Icon -->
                <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="currentColor" role="img">
                    <path d="M20.5 2h-17A1.5 1.5 0 002 3.5v17A1.5 1.5 0 003.5 22h17a1.5 1.5 0 001.5-1.5v-17A1.5 1.5 0 0020.5 2zM8 19H5v-9h3zM6.5 8.25A1.75 1.75 0 118.25 6.5 1.75 1.75 0 016.5 8.25zM19 19h-3v-4.74c0-1.42-.6-1.93-1.38-1.93A1.74 1.74 0 0013 14.19a.66.66 0 000 .14V19h-3v-9h2.9v1.3a3.11 3.11 0 012.7-1.4c1.55 0 3.36.86 3.36 3.66z"></path>
                </svg>
            </a>
            <a href="https://github.com/Juliorodrigo23" target="_blank" rel="noopener noreferrer" aria-label="GitHub Profile">
                <!-- GitHub SVG Icon -->
                <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="currentColor" role="img">
                    <path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0016 8c0-4.42-3.58-8-8-8z"></path>
                </svg>
            </a>
        </div>

        <hr class="separator" />

        <!-- Special Thanks -->
        <div class="special-thanks">
            <h4>Special Thanks</h4>
            <p>Professor Emina Soljanin</p>
            <p>& My Labmates: Michael Schleppy, Ly Minh Hoang</p>
        </div>
    </div>
</div>