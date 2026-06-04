# Telemetry-as-a-Service: Decoupling Collection from Injection for Scalable Network Monitoring

Reference implementation and reproducibility artifacts for the paper:

> Carlos Natalino, Kaida Kaeval, Hendrik Johann Kerm, Torm Järvelill, Jasper Müller, Paolo Monti, _Telemetry-as-a-Service: Decoupling Collection from Injection for Scalable Network Monitoring_, Proc. European Conference on Networks and Communications (EuCNC), June 2026.

Authors' version: https://research.chalmers.se/en/publication/552415

Telemetry-as-a-Service (TaaS) is a push-based network telemetry architecture that decouples device-facing *collectors* from pipeline-facing *injectors* and thereby isolates device credentials from the untrusted ingestion zone.

```bibtex
@inproceedings{Natalino_2026_TaaS,
  author    = {Natalino, Carlos and Kaeval, Kaida and Kerm, Hendrik Johann and J{\"a}rvelill, Torm and M{\"u}ller, Jasper and Monti, Paolo},
  title     = {Telemetry-as-a-Service: Decoupling Collection from Injection for Scalable Network Monitoring},
  booktitle={Joint European Conference on Networks and Communications & 6G Summit (EuCNC/6G Summit)}, 
  year      = {2026},
  month     = jun,
}
```

![Latency comparison](./figures/latency_comparison.svg)

## Abstract

Network telemetry has evolved from poll-based SNMP to push-based streaming protocols such as gNMI and YANG-Push, yet current architectures tightly couple device collection with pipeline injection inside monolithic collectors. Scaling telemetry processing under this model requires replicating device credentials across every collector instance, and outsourcing processing to third parties exposes management-plane access together with internal network topology. The term "telemetry-as-a-service" (TaaS) has been introduced in the literature as an API abstraction, but its architecture still combined collection and processing while retaining full device credentials. In this paper we extend the TaaS concept by separating stateful collectors, which face devices and hold credentials, from stateless injectors, which are credential-free, topology-agnostic, and horizontally scalable. The key enabler is a push-direction inversion: collectors push telemetry to injectors rather than injectors pulling from devices, creating a natural credential boundary. We present a gRPC-based protocol that preserves gNMI semantics while enforcing this boundary, and evaluate an implementation demonstrating linear throughput scaling with minimal latency overhead. The architecture enables independent scaling of collection and injection tiers, credential isolation suitable for outsourcing, and topology privacy preservation.

## Contents

This repository contains:

- A Rust workspace that implements both a traditional telemetry
  baseline (gNMI-style) and the proposed TaaS model.
- Benchmark drivers and orchestration scripts used to produce the results in the paper.
- The raw measurement results (`results/`) reported in the paper.
- A Jupyter notebook (`plots.ipynb`) that regenerates the result figures.

## Prerequisites

- **Rust 1.85+** (this workspace uses Rust edition 2024). Install via
  [rustup](https://rustup.rs/).
- **Protocol Buffers compiler** (`protoc`), required by the build script that compiles the `.proto` definitions.
- **Python 3.9+** with the packages in [`requirements.txt`](requirements.txt), only needed to regenerate the figures.

```bash
# protoc — macOS
brew install protobuf

# protoc — Ubuntu/Debian
sudo apt install protobuf-compiler

# verify
protoc --version
rustc --version
```

## Building

```bash
# Build all binaries (release mode is required for meaningful benchmarks)
cargo build --release

# Verify the four binaries were produced
ls target/release/gnmi_client target/release/gnmi_server \
   target/release/taas_client target/release/taas_server
```

## Project structure

```
.
├── Cargo.toml              # Cargo workspace manifest
├── Cargo.lock              # Pinned dependency versions (reproducible builds)
├── proto/
│   ├── gnmi/gnmi.proto     # Pull-based gNMI-style protocol (baseline)
│   └── taas/taas.proto     # Push-based TaaS protocol
├── taas-common/            # Shared library: metrics, payload generation, CSV output
├── gnmi-server/            # Binary `gnmi_server` — simulated pull-based device
├── gnmi-client/            # Binary `gnmi_client` — pull-based benchmark driver
├── taas-server/            # Binary `taas_server` — push injector
├── taas-client/            # Binary `taas_client` — push benchmark driver / collector
├── run.sh                  # Latency/throughput benchmark sweep (produces results/*.csv)
├── scale.sh                # Independent-scaling experiment (produces results/scaling/)
├── results/                # Raw measurement results reported in the paper
└── plots.ipynb             # Regenerates the result figures from results/combined.csv
```

## Binaries

### `gnmi_server` — pull-based device (baseline)

```
gnmi_server [OPTIONS]
  -a, --listen-addr <ADDR>     Listen address [default: 0.0.0.0:50051]
  -p, --payload-size <SIZE>    Updates per notification [default: 10]
```

### `gnmi_client` — pull-based benchmark driver (baseline)

```
gnmi_client [OPTIONS]
  -a, --server-addr <ADDR>     Server address [default: 127.0.0.1:50051]
  -n, --num-messages <N>       Number of requests [default: 10000]
  -p, --payload-size <SIZE>    Updates per notification [default: 10]
  -c, --concurrency <N>        Parallel requests [default: 1]
  -o, --output-csv <PATH>      Output CSV file path
```

### `taas_server` — push injector

```
taas_server [OPTIONS]
  -a, --listen-addr <ADDR>     Listen address [default: 0.0.0.0:50051]
```

### `taas_client` — push benchmark driver / collector

```
taas_client [OPTIONS]
  -a, --server-addr <ADDR>     Server address [default: 127.0.0.1:50051]
  -n, --num-messages <N>       Number of messages to send [default: 10000]
  -p, --payload-size <SIZE>    Updates per notification [default: 10]
  -c, --concurrency <N>        Parallel requests [default: 1]
  -o, --output-csv <PATH>      Output CSV file path
      --source-id <ID>         Source identifier [default: taas-client-1]
```

## Reproducing the results

The committed contents of `results/` were produced by the two scripts below on a
single machine using the loopback interface. Re-running them overwrites the
corresponding files in `results/`. Absolute numbers depend on the host; the
relative comparison between the pull and push models is the reproducible result.

### 1. Latency and throughput sweep

[`run.sh`](run.sh) sweeps payload sizes `{10, 100, 1000}` updates/message and
concurrency levels `{1, 10, 100}` (50,000 messages per configuration) for both
protocols, then concatenates everything into `results/combined.csv`.

```bash
cargo build --release
./run.sh
```

Outputs:

- `results/gnmi_p<P>_c<C>.csv`, `results/taas_p<P>_c<C>.csv` — one file per
  configuration.
- `results/combined.csv` — all configurations stacked, consumed by `plots.ipynb`.

### 2. Independent-scaling experiment

[`scale.sh`](scale.sh) validates that collectors (clients) and injectors
(servers) scale independently. It runs three scenarios — fixing one tier while
varying the other, and scaling both 1:1 — and records aggregate throughput per
configuration.

```bash
cargo build --release
./scale.sh
```

Outputs:

- `results/scaling/c<NC>_i<NI>_coll<K>.csv` — per-collector measurements.
- `results/scaling/summary.csv` — aggregate throughput per
  (collectors, injectors) configuration.

### Quick manual run

```bash
# Terminal 1: start the push injector
./target/release/taas_server -a 0.0.0.0:50052

# Terminal 2: push 1,000 messages at concurrency 10
./target/release/taas_client -a 127.0.0.1:50052 -n 1000 -c 10 -o taas_quick.csv
```

## Generating the figures

`plots.ipynb` reads `results/combined.csv` and writes the result figures into a
local `figures/` directory (created automatically), in PNG, SVG, EPS, and PDF.

```bash
python3 -m venv venv && source venv/bin/activate
pip install -r requirements.txt

# Run all cells (writes figures/ and prints the summary tables)
jupyter nbconvert --to notebook --execute --inplace plots.ipynb
# or open it interactively:
jupyter lab plots.ipynb
```

The notebook produces: `latency_comparison`, `throughput_comparison`,
`latency_vs_throughput`, and `overhead_percentage`, plus the summary tables used
in the paper.

## Output format

### CSV columns

| Column                | Description                                   |
|-----------------------|-----------------------------------------------|
| `protocol`            | `gNMI` or `TAAS`                              |
| `mode`                | `pull` (gNMI) or `push` (TaaS)               |
| `concurrency`         | Number of parallel requests                   |
| `payload_size`        | Updates per notification                      |
| `total_messages`      | Total requests attempted                      |
| `successful_messages` | Successful requests                           |
| `failed_messages`     | Failed requests                               |
| `duration_secs`       | Total benchmark duration                      |
| `latency_p50_us`      | 50th percentile latency (microseconds)        |
| `latency_p95_us`      | 95th percentile latency                       |
| `latency_p99_us`      | 99th percentile latency                       |
| `latency_min_us`      | Minimum latency                               |
| `latency_max_us`      | Maximum latency                               |
| `latency_mean_us`     | Mean latency                                  |
| `messages_per_sec`    | Throughput (messages/second)                  |
| `bytes_per_sec`       | Throughput (bytes/second)                     |
| `total_bytes`         | Total bytes transferred                       |

Latency is measured per request, from sending the request to receiving the
response. Percentiles are computed with an HDR histogram.

## License

Released under the MIT License. See [LICENSE](LICENSE).
