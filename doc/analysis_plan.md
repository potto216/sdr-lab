# SigMF Capture Analysis Plan

This document identifies open source tools that can graphically analyze SDR captures produced by this repository. The Rust SoapyRemote client writes SigMF `.sigmf-data` files with matching `.sigmf-meta` JSON metadata, so the best path is to use existing SigMF-aware viewers and analysis environments before building custom UI.

For this project, **Inspectrum is the strongest immediate fit**, with **GNU Radio Companion** as the more extensible analysis environment. For browser-based sharing, **IQEngine** is worth evaluating.

Because the repository already produces SigMF captures, several existing tools can consume the output directly.

## Recommended projects

| Project                       |                                   SigMF support | Best use                                                             | Main limitation                                             |
| ----------------------------- | ----------------------------------------------: | -------------------------------------------------------------------- | ----------------------------------------------------------- |
| **Inspectrum**                |                                          Direct | Interactive examination of individual recordings                     | Limited general statistical analysis                        |
| **GNU Radio Companion**       |                    Direct, through SigMF Source | Custom DSP, measurements, filtering, plots, and repeatable analysis  | Requires constructing a flowgraph                           |
| **IQEngine**                  |                Native and central to its design | Web-based browsing, sharing, annotation, and large remote recordings | More infrastructure and still described as work in progress |
| **JupyterLab + sigmf-python** |                   Direct through Python library | Statistical analysis and custom interactive plots                    | Less turnkey than a dedicated desktop application           |
| **Universal Radio Hacker**    | Primarily protocol/reverse-engineering oriented | Investigating digital bursts and unknown protocols                   | Not a general-purpose statistical RF laboratory             |

## 1. Inspectrum: best first choice

Inspectrum is specifically designed to analyze recorded SDR signals rather than operate an SDR live.

It supports:

* Direct opening of `.sigmf-meta` and `.sigmf-data`
* Large recordings, including files over 100 GB
* Zoomable and pannable spectrograms
* Amplitude, instantaneous frequency, phase, and IQ plots
* Measurement cursors
* Symbol-rate and period measurements
* Export of selected samples and demodulated data

These are all built-in features rather than something you would have to write. ([GitHub][1])

A user should be able to do something as simple as:

```bash
inspectrum capture.sigmf-meta
```

This is probably the right default viewer to document in `sdr-lab`.

### Where Inspectrum fits especially well

It is excellent for:

* Finding bursts in a long recording
* Zooming down to individual symbols
* Comparing I and Q
* Looking at phase and instantaneous frequency
* Estimating baud or repetition rate
* Selecting and exporting an interesting interval
* Examining modulation visually

### Where it falls short

It is not intended to be a broad statistical-analysis package. It will not naturally give users workflows such as:

* Histograms over selected intervals
* Mean, variance, skewness, and kurtosis
* Autocorrelation and cross-correlation studies
* Occupied-bandwidth summaries
* Noise-floor distributions
* Welch PSD comparisons across captures
* Batch comparisons of many recordings
* Statistical hypothesis tests

For those, I would pair it with a second tool rather than try to extend Inspectrum heavily.

## 2. GNU Radio Companion: best graphical analysis workbench

GNU Radio has built-in SigMF source and sink blocks, so a flowgraph can read your capture and use metadata such as datatype and sample rate. The SigMF project itself identifies GNU Radio’s built-in source and sink blocks as an official way to use SigMF recordings. ([GitHub][2])

A reusable analysis flowgraph could contain:

```text
SigMF Source
    |
    +--> QT GUI Time Sink
    |
    +--> QT GUI Frequency Sink
    |
    +--> QT GUI Waterfall Sink
    |
    +--> Complex to Mag^2 --> Statistics/Histogram
    |
    +--> Correlate / Filters / Demodulators
```

GNU Radio provides FFT, time-domain, constellation, and other plotting sinks, and GRC lets users build the processing chain graphically. ([Wikipedia][3])

### Why it fits your project

You could distribute one or more ready-made `.grc` files with `sdr-lab`, for example:

```text
analysis/
├── sigmf_basic_viewer.grc
├── sigmf_burst_analyzer.grc
├── sigmf_fsk_analyzer.grc
├── sigmf_am_analyzer.grc
└── sigmf_statistics.grc
```

The user would choose a `.sigmf-meta` file and press Run. That is much less work than developing a new application, while still allowing you to add specialized analysis later.

Useful controls could include:

* File chooser
* Start sample
* Number of samples
* FFT size
* Window function
* Averaging factor
* Frequency offset
* Decimation
* Low-pass bandwidth
* Display range
* Trigger threshold

### One important design consideration

Recorded files can be processed much faster than real time. GUI sinks are usually easier to use when you either:

* throttle playback to approximately the recording sample rate, or
* read selected finite regions instead of streaming the whole file.

For large captures, region-based analysis is generally preferable.

## 3. IQEngine: best browser-based direction

IQEngine is a web application designed around SigMF recordings. Its interface includes a recording browser and an interactive spectrogram viewer. It also supports metadata, annotations, partial downloading of large recordings, and sharing through links.

This would be attractive when you eventually want:

* A shared capture library
* Multiple human analysts
* Browser-based access
* Annotations attached to signal regions
* Remote storage
* Links to a particular recording
* Analysis without downloading an entire multi-gigabyte file

The partial-loading feature is particularly valuable for large recordings: the user downloads only the portion currently being viewed rather than the whole file.

However, its README describes it as a work in progress and says its file browser currently supports Azure storage.  Therefore, I would treat IQEngine as a promising second-stage project, not your only analysis solution.

## 4. JupyterLab: best complement for statistics

For the “statistical analysis” portion, there is no single mature open-source SDR GUI that combines all of the following equally well:

* Spectrogram navigation
* Sample-level RF inspection
* Metadata editing
* Rich descriptive statistics
* Arbitrary DSP
* Batch analysis
* Reproducible reports

A practical solution is **JupyterLab plus the official `sigmf` Python package**. The SigMF project documents `sigmf-python` as its official Python interface. ([GitHub][2])

You would not need to develop an application. You could provide a notebook with interactive controls built from existing packages:

```text
sigmf-python
numpy
scipy
matplotlib
plotly
ipywidgets
pandas
holoviews
datashader
```

A notebook could provide:

* Recording and metadata summary
* Selectable start time and duration
* Time-domain I, Q, magnitude, and phase plots
* PSD and FFT plots
* Spectrogram
* IQ constellation
* Amplitude histogram
* Phase histogram
* Mean and variance
* RMS and peak power
* Crest factor
* Skewness and kurtosis
* Autocorrelation
* Spectral centroid
* Occupied bandwidth
* SNR estimates
* Comparison between multiple captures

Using Plotly or HoloViews would provide zooming, hovering, selections, and linked axes without writing a full GUI.

## My suggested combination

I would not choose only one tool. I would define a small, layered workflow:

### Level 1: immediate visual inspection

Use **Inspectrum**.

```bash
inspectrum recording.sigmf-meta
```

This should be the recommended first command in your documentation.

### Level 2: configurable DSP analysis

Provide a few **GNU Radio Companion** flowgraphs that read SigMF directly.

This gives users graphical controls and lets them add filters, demodulators, correlations, and measurements.

### Level 3: statistics and reproducibility

Provide one **Jupyter notebook** that opens a SigMF recording and presents common statistical plots and measurements.

The notebook should be an analysis template, not a new application.

### Level 4: shared capture archive

Evaluate **IQEngine** when you want browser-based collaboration and central storage.

## Suggested repository layout

```text
sdr-lab/
├── soapyremote-client/
├── captures/
├── analysis/
│   ├── README.md
│   ├── gnuradio/
│   │   ├── sigmf_viewer.grc
│   │   ├── sigmf_burst_analysis.grc
│   │   └── sigmf_modulation_analysis.grc
│   └── notebooks/
│       ├── sigmf_explorer.ipynb
│       └── requirements.txt
└── scripts/
    ├── inspect-capture
    └── validate-sigmf
```

The `inspect-capture` script could simply locate the metadata file and launch Inspectrum:

```bash
#!/usr/bin/env bash
set -euo pipefail

input="${1:?Usage: inspect-capture CAPTURE.sigmf-meta}"

if [[ "$input" == *.sigmf-data ]]; then
    input="${input%.sigmf-data}.sigmf-meta"
fi

if [[ ! -f "$input" ]]; then
    echo "Metadata file not found: $input" >&2
    exit 1
fi

exec inspectrum "$input"
```

## SigMF metadata details to verify

To maximize compatibility with these tools, each recording should consistently include at least:

```json
{
  "global": {
    "core:datatype": "cf32_le",
    "core:sample_rate": 2000000,
    "core:version": "1.2.0"
  },
  "captures": [
    {
      "core:sample_start": 0,
      "core:frequency": 100000000
    }
  ],
  "annotations": []
}
```

The key fields are:

* `core:datatype`
* `core:sample_rate`
* `core:version`
* `core:sample_start`
* `core:frequency`, where applicable

This follows the general structure shown by the SigMF project. ([GitHub][2])

## Bottom-line recommendation

Start with:

1. **Inspectrum as the default human viewer**
2. **A reusable GNU Radio flowgraph for deeper DSP**
3. **A Jupyter notebook for statistical analysis**

That combination gives you most of what a custom application would provide, without committing to maintaining a new GUI. IQEngine becomes attractive later when sharing, centralized storage, and browser access become more important.

[1]: https://github.com/miek/inspectrum "GitHub - miek/inspectrum: Radio signal analyser · GitHub"
[2]: https://github.com/sigmf/SigMF "GitHub - sigmf/SigMF: The Signal Metadata Format Specification · GitHub"
[3]: https://en.wikipedia.org/wiki/GNU_Radio?utm_source=chatgpt.com "GNU Radio"
