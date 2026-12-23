<p align="center">
  <img src="rust/sunder/crates/desktop/assets/icon.png" width="96" height="96" alt="Sunder">
</p>

# Sunder

Sunder is a Windows desktop app. It watches traffic on your PC, scores labelled traffic samples and CSV files, and shows the evidence behind each prediction. Analysis runs on your CPU. After installation it needs no internet connection, account or API key.

> **Read this first.** Sunder is a research prototype. Its models were trained and validated on the DataSense dataset, and the live model has not been validated on traffic from a real PC. A prediction is a reason to look closer. It is not a detection, and it does not show that a machine is safe. See [What Sunder can and cannot tell you](#what-sunder-can-and-cannot-tell-you).

## Latest release

**Sunder 0.7.1.1**: a small installer, a big download, and no admin rights needed.

- **Download:** [`Sunder-Setup-0.7.1.1.exe`](https://github.com/KingKartik9666/Sunder/releases/tag/v0.7.1.1-windows) (about 14 MB). It fetches the app in two parts (about 878 MB) from the same release, checks each part against SHA-256 values built into the installer, and installs for your Windows account.
- **Verify:** `SHA256SUMS-0.7.1.1.txt` in the same release lists the digests.
- **Needs:** Windows 10 or 11, 64-bit. The installer and app are not code-signed, so SmartScreen may warn. Choose **More info**, then **Run anyway**.
- **Optional:** the language model (2.5 GB) downloads on first start. Without it, written explanations use clearly labelled template text.
- **Live packet mode:** install [Npcap](https://npcap.com) yourself. Sunder does not install it.
- **Notes:** [docs/UPDATES_0.7.1.1.md](docs/UPDATES_0.7.1.1.md)

## What it does

| Area | What you get |
| --- | --- |
| **Connections & traffic** | OS adapter counters and connection states, with transparent rules. |
| **Packet headers** (needs Npcap) | Passive header capture on the adapter you choose. Each 10-second window gets a prediction from the live 77-class model. Only traffic involving that adapter is analyzed, and no payloads or PCAP files are saved. |
| **Samples** | Real DataSense validation observations, with the supplied label beside the prediction. |
| **CSV analysis** | Up to 500 rows and 10 MiB per file, in the 445-column v3 format. Data stays in session memory, and exports are explicit. |
| **Explanations** | Exact TreeSHAP for tree models, approximate SHAP for neural and hybrid models, and a LIME-style local surrogate. |
| **Written explanations** (optional) | Qwen3-4B text, checked sentence by sentence against the evidence before it is shown. |

## The 77 classes

The CSV models and the live model predict one of **77 classes**. The names come from the dataset and fall into its eight families:

| Family | Classes |
| --- | ---: |
| benign | 1 |
| bruteforce | 2 |
| ddos | 25 |
| dos | 37 |
| malware | 2 |
| mitm | 3 |
| recon | 2 |
| web | 5 |
| **Total** | **77** |

**How 84 labels became 77**

- **`recon_scan`** merges eight reconnaissance probe labels: five host-discovery ping types (ARP, TCP ACK, TCP SYN, TCP SYN stealth and UDP), an OS scan, a port scan and a vulnerability scan. The exported features could not separate these probes. Separate models for them stayed near chance, so they share one class.
- **`recon_ping-sweep`** stays a separate training class. Since Sunder 0.6.0, its probability is added to `recon_scan` before the final decision, so ping sweep is never the displayed verdict. The live model does the same.

<details>
<summary>All 77 labels, in model index order</summary>

The index is the position in the model's output, counted from zero.

| Index | Label | Family | Note |
| ---: | --- | --- | --- |
| 0 | `benign` | benign |  |
| 1 | `bruteforce_dictionary-ssh` | bruteforce |  |
| 2 | `bruteforce_dictionary-telnet` | bruteforce |  |
| 3 | `ddos_ack-frag-flood-port-1883` | ddos |  |
| 4 | `ddos_ack-frag-flood-port-80` | ddos |  |
| 5 | `ddos_connect-flood` | ddos |  |
| 6 | `ddos_http-flood-port-1883` | ddos |  |
| 7 | `ddos_http-flood-port-80` | ddos |  |
| 8 | `ddos_icmp-flood` | ddos |  |
| 9 | `ddos_icmp-frag-flood` | ddos |  |
| 10 | `ddos_mqtt-publish-flood` | ddos |  |
| 11 | `ddos_push-ack-flood-port-1883` | ddos |  |
| 12 | `ddos_push-ack-flood-port-80` | ddos |  |
| 13 | `ddos_rst-fin-flood-port-1883` | ddos |  |
| 14 | `ddos_rst-fin-flood-port-80` | ddos |  |
| 15 | `ddos_slowloris-port-1883` | ddos |  |
| 16 | `ddos_slowloris-port-554` | ddos |  |
| 17 | `ddos_slowloris-port-80` | ddos |  |
| 18 | `ddos_slowloris-port-8000` | ddos |  |
| 19 | `ddos_syn-flood-port-1883` | ddos |  |
| 20 | `ddos_syn-flood-port-80` | ddos |  |
| 21 | `ddos_synonymousip-flood-port-1883` | ddos |  |
| 22 | `ddos_synonymousip-flood-port-80` | ddos |  |
| 23 | `ddos_tcp-flood-port-1883` | ddos |  |
| 24 | `ddos_tcp-flood-port-80` | ddos |  |
| 25 | `ddos_udp-flood-port-1883` | ddos |  |
| 26 | `ddos_udp-flood-port-80` | ddos |  |
| 27 | `ddos_udp-frag-flood` | ddos |  |
| 28 | `dos_ack-frag-flood-port-1883` | dos |  |
| 29 | `dos_ack-frag-flood-port-80` | dos |  |
| 30 | `dos_connect-flood` | dos |  |
| 31 | `dos_http-flood-port-1883` | dos |  |
| 32 | `dos_http-flood-port-443` | dos |  |
| 33 | `dos_http-flood-port-554` | dos |  |
| 34 | `dos_http-flood-port-6668` | dos |  |
| 35 | `dos_http-flood-port-80` | dos |  |
| 36 | `dos_http-flood-port-9595` | dos |  |
| 37 | `dos_icmp-flood` | dos |  |
| 38 | `dos_icmp-frag-flood` | dos |  |
| 39 | `dos_mqtt-publish-flood` | dos |  |
| 40 | `dos_push-ack-flood-port-1883` | dos |  |
| 41 | `dos_push-ack-flood-port-80` | dos |  |
| 42 | `dos_rst-fin-flood-port-1883` | dos |  |
| 43 | `dos_rst-fin-flood-port-80` | dos |  |
| 44 | `dos_slowloris-port-1883` | dos |  |
| 45 | `dos_slowloris-port-554` | dos |  |
| 46 | `dos_slowloris-port-80` | dos |  |
| 47 | `dos_slowloris-port-8000` | dos |  |
| 48 | `dos_syn-flood-port-1883` | dos |  |
| 49 | `dos_syn-flood-port-22` | dos |  |
| 50 | `dos_syn-flood-port-23` | dos |  |
| 51 | `dos_syn-flood-port-443` | dos |  |
| 52 | `dos_syn-flood-port-554` | dos |  |
| 53 | `dos_syn-flood-port-557` | dos |  |
| 54 | `dos_syn-flood-port-80` | dos |  |
| 55 | `dos_synonymousip-flood-port-1883` | dos |  |
| 56 | `dos_synonymousip-flood-port-80` | dos |  |
| 57 | `dos_tcp-flood-port-1883` | dos |  |
| 58 | `dos_tcp-flood-port-22` | dos |  |
| 59 | `dos_tcp-flood-port-23` | dos |  |
| 60 | `dos_tcp-flood-port-443` | dos |  |
| 61 | `dos_tcp-flood-port-554` | dos |  |
| 62 | `dos_tcp-flood-port-80` | dos |  |
| 63 | `dos_udp-flood` | dos |  |
| 64 | `dos_udp-frag-flood` | dos |  |
| 65 | `malware_mirai-syn-flood` | malware |  |
| 66 | `malware_mirai-udp-flood` | malware |  |
| 67 | `mitm_arp-spoofing` | mitm |  |
| 68 | `mitm_impersonation` | mitm |  |
| 69 | `mitm_ip-spoofing` | mitm |  |
| 70 | `recon_scan` | recon | merged from eight recon probe labels |
| 71 | `recon_ping-sweep` | recon | probability added to recon_scan before the decision |
| 72 | `web_backdoor-upload` | web |  |
| 73 | `web_command-injection` | web |  |
| 74 | `web_sql-injection` | web |  |
| 75 | `web_sql-injection-blind` | web |  |
| 76 | `web_xss` | web |  |

</details>

Notes on the labels:

- The labels are the dataset's own. Some classes are rare, so their scores are unstable.
- Per-class results are uneven. Some classes are missed on the assessment split, and some have only a handful of rows. This README does not reproduce per-class figures.
- The 77 classes form a closed set. In live monitoring, confidence below 20 % shows **Unfamiliar traffic** and no attack label.

## Models and evidence

The desktop runs ten full-schema CSV models. The default is **TabM + XGBoost + KAN**.

- Random Forest, XGBoost, KAN, HEM-derived, TabM-NE, TabM-Hier, TabM-Hier-NE, TabM + XGBoost, TabM + XGBoost + KAN and TabPack + XGBoost. TabPack has an internal auxiliary branch, which is not a separate choice.
- **HEM-derived** is a closed-set adaptation trained on DataSense. It is not the published HEM model. HEM is an external repository and is not included here, and the original HEM is not part of the desktop runtime.
- **Live model:** `live77_xgboost`, an XGBoost model over 252 packet-header features, with 77 classes and 10-second windows.

| Measurement | Result | What it means |
| --- | --- | --- |
| Default model, accuracy on the assessment split (7,225 rows) | **94.82 %** (95 % scenario-bootstrap interval 84.5–98.0 %) | Validation evidence from within the DataSense capture. The held-out test set has never been scored. |
| Live model | No live accuracy claimed | Dataset-trained and not validated on real traffic from this PC. The held-out test was not used. |

The original DataSense validation split has three roles:

- **Tuning** rows choose models and settings.
- **Calibration** rows fit the probability calibration.
- **Assessment** rows are reported once and never used to choose anything.

The locked test split has never been scored.

## Explanations and written text

- **TreeSHAP** gives exact signed contributions for supported tree models. Sunder checks that they add up to the model's raw margin. Neural and hybrid SHAP is approximate. SHAP values are neither probabilities nor causes.
- **LIME** in Sunder is a native LIME-style grouped surrogate. It is not the Python `lime` package, so its numbers are not directly comparable with it.
- **Written explanations** (optional) come from Qwen3-4B-Instruct-2507 (Q4_K_M), which runs locally through llama.cpp. It uses the GPU when one is available and falls back to the CPU. It rewrites the selected explanation in plain English. Each sentence is checked against the evidence and marked **Model**. If a sentence fails the check, or the model is unavailable, labelled template text appears instead. The model does not decide whether a classification is right.

## What Sunder can and cannot tell you

- The models were trained and validated on DataSense, a labelled dataset. Its provenance has not been independently verified as CIC-IIoT2025.
- Validation covers one dataset capture. It does not predict how a model would perform on your traffic.
- Unknown and zero-day attacks have not been validated.
- Packet-header rules and the model can disagree. Neither one confirms an incident, and a quiet result does not prove that a machine is safe.
- Sunder observes passively. It does not block, isolate or send traffic.
- Written explanations can be wrong. Check them against the evidence shown beside them.
- Detailed research records are not published in this repository.

## Build from source

Requirements:

- Windows 10 or 11, 64-bit
- The Rust toolchain pinned in `rust/sunder/rust-toolchain.toml`, with the Microsoft C++ build tools
- Python 3.11, as used in CI, for the demo and tests

The repository does not include model weights, datasets or the language model. A full source build needs the approved local assets described in [docs/NATIVE_APP.md](docs/NATIVE_APP.md). Most people should use the installer above.

The offline demo uses synthetic data and needs none of those assets:

```powershell
python -m venv .venv
.\.venv\Scripts\python.exe -m pip install -r requirements.txt
.\.venv\Scripts\python.exe run_demo.py --sample ddos
```

The other samples are `benign`, `scan` and `unknown`.

Tests:

```powershell
.\.venv\Scripts\python.exe -m pytest evaluation -v
cd rust\sunder
cargo test -p sunder-desktop
```

CI runs the Python tests that need no local-only data. See [.github/workflows/ci.yml](.github/workflows/ci.yml). The other tests need assets that are not in Git.

## Repository layout

| Path | Contents |
| --- | --- |
| `rust/sunder/` | Native app: desktop UI, runtime, models, explanations and the installer crate |
| `framework/` | Python helpers: CSV contracts, detection, XAI, retrieval and language glue |
| `experiment/` | Research scripts for data preparation and training |
| `evaluation/` | pytest suite and small synthetic fixtures |
| `tools/` | Build, staging, packing and verification scripts |
| `docs/` | Technical guides and release notes |
| `downloads/` | Download page |
| `run_desktop.py`, `run_demo.py` | Start the app from a built copy; run the offline demo |

## Documentation

- [NATIVE_APP.md](docs/NATIVE_APP.md): architecture, build and verification
- [LIVE_MONITORING.md](docs/LIVE_MONITORING.md): live modes, rules and limits
- [XAI_CHAT.md](docs/XAI_CHAT.md): explanations and the written-explanation model
- [RAG.md](docs/RAG.md): offline retrieval for explanations
- [UPDATES_0.7.1.1.md](docs/UPDATES_0.7.1.1.md) and the other `docs/UPDATES_*.md` files: release notes

## License

No license has been chosen for this repository yet. Third-party code keeps its own license, including the vendored crates in `rust/sunder/vendor/`.
