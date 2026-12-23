# Live monitoring

Live monitoring watches this PC's network traffic passively and shows what it sees. It is an observation tool, not a verdict. Sunder does not block, isolate or send traffic. A quiet result does not prove that a machine is safe.

## Modes

Choose a mode under **Observation mode**. The app uses these labels:

| Label | Reads | Shows |
| --- | --- | --- |
| Connections & traffic | OS adapter counters and connection states | Traffic rates, connection states and rule outcomes |
| Packet headers, requires Npcap | Passive packet headers on the selected adapter | Header counts for each window and a prediction from the live 77-class model |

## Start and stop

1. Choose the active network adapter.
2. Choose an observation mode.
3. Press **Start monitoring**. Observation starts only when you press it.
4. Press **Stop** before you change the adapter or the mode, and when you are finished.

## Npcap

Packet headers need [Npcap](https://npcap.com), a separately licensed driver. Sunder does not bundle or install it, and the installer does not offer it. Connections & traffic works without Npcap.

## The packet-header model

- The live model is `live77_xgboost`. It is an XGBoost model with 77 classes over 252 packet-header features.
- A window is scored only when its measured length is within 10 ± 1 seconds. Other windows show no prediction.
- When confidence is below 20 %, Sunder shows **Unfamiliar traffic** and no attack label.
- The ping-sweep probability is added to `recon_scan` before the final decision. The README explains the 77 classes.
- The model was trained on DataSense windows. It has not been validated on real traffic from this PC, and the held-out test set was not used. Treat each verdict as a hint to look closer.

## Rules

Rules are fixed thresholds. Each rule reports the observed value and the threshold it crossed. They are not statistical detectors.

- **Connections & traffic:** 40 or more connections in `SYN_SENT` at the same time raise a *connection attempt burst* rule.
- **Packet headers:** a window with at least 100 packets, at least 80 % SYN-only packets and at least 50 SYN-only packets per second raises a *SYN burst* rule. A window with 25 or more distinct destination ports for one source–destination pair raises a *port sweep* rule.

Rules and the model can disagree. Neither one confirms an intent or an incident.

## Privacy

Packet capture is non-promiscuous and covers only traffic that involves the selected adapter. Sunder does not save payloads or PCAP files. CSV uploads and results stay in session memory until you export them.

## Limits

- No alert proves safety, and no missing alert means a machine is clean.
- Only packet headers are analyzed. Sunder does not inspect payloads.
- Unknown and zero-day attacks have not been validated.
- Nothing is blocked, isolated or transmitted.
