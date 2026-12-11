# View 8: Zero Trust Tunnels & WARP

Monitor Cloudflare Zero Trust Tunnels, inspect ingress routing rules, and control local `warp-cli` and `cloudflared` sidecars directly from the terminal.

## Layout

- **Left Pane**: Cloudflare Tunnels table displaying tunnel status, name, ID, active replica count, and configuration source.
- **Top-Right Pane**: Ingress routing rules for the selected tunnel (`hostname` and `path` mapped to target `service`).
- **Bottom-Right Pane**: Local system status for `warp-cli` (connection state, operating mode, organization) and `cloudflared` (binary path and version).

## Shortcuts

- `w`: Connect or disconnect the local Cloudflare WARP client (`warp-cli --accept-tos`).
- `m`: Cycle WARP operating mode (`WARP` / `DoH`).
- `s`: Switch focus between the Tunnels list and ingress rules table.
- `/`: Filter tunnels by name or ID.
