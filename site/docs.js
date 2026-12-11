(function () {
  const DOC_SECTIONS = [
    {
      group: 'Introduction',
      items: [
        {
          id: 'overview',
          title: 'Overview',
          lead: 'A Rust-powered, keyboard-driven Terminal User Interface for managing Cloudflare infrastructure.',
          html: `
            <h2 id="what-is-flaretui">What is flareTUI?</h2>
            <p><code>flareTUI</code> is a terminal application built with Rust, <code>ratatui</code>, <code>tokio</code>, and embedded SQLite (<code>rusqlite</code>). It consolidates routine Cloudflare administration tasks into an eight-tab keyboard-centric workspace so you can inspect resources, edit DNS records, tail Worker logs, query D1 databases, and manage Zero Trust tunnels without leaving your shell or tmux session.</p>
            <h2 id="why-flaretui">Why flareTUI?</h2>
            <ul>
              <li><strong>Immediate startup:</strong> Normalized Cloudflare resources are cached locally in SQLite so the UI renders in milliseconds before network requests complete.</li>
              <li><strong>Unified keyboard workflow:</strong> Navigate across all eight views using number keys (<code>1</code>–<code>8</code>), Vim-style movement (<code>j</code>/<code>k</code>), and a fuzzy Command Palette (<code>Ctrl+P</code>).</li>
              <li><strong>Safe mutations:</strong> Destructive operations such as deleting DNS records, purging zone cache, or rolling back Pages deployments require explicit confirmation.</li>
              <li><strong>Local daemon integration:</strong> Inspects local <code>cloudflared</code> installations and controls <code>warp-cli</code> without blocking the terminal event loop.</li>
            </ul>
            <h2 id="supported-services">Supported Services</h2>
            <div class="docs-table-wrap">
              <table class="docs-table">
                <thead><tr><th>Tab</th><th>Service Area</th><th>Primary Capabilities</th></tr></thead>
                <tbody>
                  <tr><td><code>1</code></td><td>Zones &amp; DNS</td><td>Zone list, DNS CRUD, proxy toggle, Zone Inspector, BIND export</td></tr>
                  <tr><td><code>2</code></td><td>Workers</td><td>Script metadata, routes, bindings, Live Tail attach</td></tr>
                  <tr><td><code>3</code></td><td>Pages</td><td>Project list, deployment history, build logs, production rollback</td></tr>
                  <tr><td><code>4</code></td><td>D1 &amp; KV</td><td>D1 SQL Console, Workers KV key/JSON browser, R2 bucket explorer</td></tr>
                  <tr><td><code>5</code></td><td>Live Tail</td><td>WebSocket log streaming (<code>trace-v1</code>), regex grep, pause/follow</td></tr>
                  <tr><td><code>6</code></td><td>Security &amp; WAF</td><td>Security events, WAF rulesets toggle/priority, threat analytics</td></tr>
                  <tr><td><code>7</code></td><td>Domains &amp; Registrar</td><td>Domain portfolio, WHOIS, DNSSEC, auto-renew, transfer lock, registration</td></tr>
                  <tr><td><code>8</code></td><td>Tunnels &amp; WARP</td><td>Cloudflare Tunnels status, ingress routing, local <code>warp-cli</code> &amp; <code>cloudflared</code></td></tr>
                </tbody>
              </table>
            </div>
          `
        }
      ]
    },
    {
      group: 'Getting Started',
      items: [
        {
          id: 'installation',
          title: 'Installation',
          lead: 'Install flareTUI via Cargo, the automated shell installer, or by compiling from source.',
          html: `
            <h2 id="system-requirements">System Requirements</h2>
            <ul>
              <li><strong>Operating System:</strong> Linux, macOS, or Windows.</li>
              <li><strong>Terminal:</strong> TrueColor and Unicode box-drawing support (tested on Alacritty, Kitty, WezTerm, Ghostty, Zellij, and tmux).</li>
              <li><strong>Optional Local Binaries:</strong> <code>warp-cli</code> and <code>cloudflared</code> for Tab 8 local sidecar controls.</li>
            </ul>
            <h2 id="cargo-install">Install via Cargo (crates.io)</h2>
            <p>Requires Rust 1.80 or newer:</p>
            <div class="docs-pre-wrap"><div class="docs-pre-header"><span>bash</span><button class="copy-btn" type="button" onclick="copyText('cargo install flare-tui', this)"><span class="copy-label">Copy</span></button></div><pre><code>cargo install flare-tui</code></pre></div>
            <h2 id="shell-installer">Automated Shell Installer (Linux &amp; macOS)</h2>
            <p>Downloads the latest release archive matching your OS and architecture (<code>x86_64</code> or <code>aarch64</code>) and installs the binary to <code>~/.local/bin/flareTUI</code> (or <code>/usr/local/bin/flareTUI</code> if writable):</p>
            <div class="docs-pre-wrap"><div class="docs-pre-header"><span>bash</span><button class="copy-btn" type="button" onclick="copyText('curl -sSL https://flaretui.iamkidus.et/install.sh | bash', this)"><span class="copy-label">Copy</span></button></div><pre><code>curl -sSL https://flaretui.iamkidus.et/install.sh | bash</code></pre></div>
            <h2 id="building-from-source">Building from Source</h2>
            <p>The repository pins Rust <code>1.89.0</code> via <code>rust-toolchain.toml</code>:</p>
            <div class="docs-pre-wrap"><div class="docs-pre-header"><span>bash</span><button class="copy-btn" type="button" onclick="copyText('git clone https://github.com/KidusAlemayehu/flareTUI.git && cd flareTUI && cargo build --release', this)"><span class="copy-label">Copy</span></button></div><pre><code>git clone https://github.com/KidusAlemayehu/flareTUI.git
cd flareTUI
cargo build --release
./target/release/flareTUI</code></pre></div>
          `
        },
        {
          id: 'authentication',
          title: 'Authentication',
          lead: 'Connect your Cloudflare account using browser OAuth (PKCE), a manual API token, or environment variables.',
          html: `
            <h2 id="auth-methods">Authentication Methods</h2>
            <p>On first launch without stored credentials, <code>flareTUI</code> starts in cached mode and opens the authentication prompt. You can also press <code>a</code> or <code>Ctrl+A</code> at any time.</p>
            <h3 id="browser-oauth">1. Browser Login (OAuth with PKCE)</h3>
            <p>Select Browser Login in the authentication modal to start a local loopback callback server on <code>127.0.0.1</code> and open Cloudflare's authorization page in your default browser. After approval, the token is captured and saved to your active profile.</p>
            <h3 id="manual-token">2. Manual API Token</h3>
            <p>Create a scoped User API Token in the Cloudflare Dashboard and paste it into the token input field in the authentication modal.</p>
            <h3 id="env-var">3. Environment Variable</h3>
            <p>Set <code>CLOUDFLARE_API_TOKEN</code> in your shell before launching <code>flareTUI</code>:</p>
            <div class="docs-pre-wrap"><div class="docs-pre-header"><span>bash</span><button class="copy-btn" type="button" onclick="copyText('export CLOUDFLARE_API_TOKEN=\"your_token_here\"\\nflareTUI', this)"><span class="copy-label">Copy</span></button></div><pre><code>export CLOUDFLARE_API_TOKEN="your_token_here"
flareTUI</code></pre></div>
            <h2 id="recommended-permissions">Recommended Token Permissions</h2>
            <ul>
              <li><strong>Zone:</strong> Zone Read, Zone Settings Edit, DNS Edit, Cache Purge</li>
              <li><strong>Account:</strong> Workers Scripts Read, Workers Tail Read, Cloudflare Pages Edit, D1 Edit, Workers KV Storage Read, R2 Read, Cloudflare Tunnel Read</li>
              <li><strong>Security &amp; Registrar:</strong> Firewall Services Edit, Analytics Read, Registrar Domains Edit</li>
            </ul>
            <div class="callout"><div class="callout-title">Session Logout</div><p>Press <code>Ctrl+L</code> or run <code>Log Out Active Session</code> from the Command Palette to clear the active profile token and return to cached mode.</p></div>
          `
        }
      ]
    },
    {
      group: 'User Guide',
      items: [
        {
          id: 'navigation',
          title: 'Interface & Navigation',
          lead: 'Understand the layout structure, pane focus switching, and multi-account profile management.',
          html: `
            <h2 id="layout-structure">Layout Structure</h2>
            <p>The interface consists of three horizontal regions:</p>
            <ul>
              <li><strong>Header bar:</strong> Displays the active account profile, connection state (<code>Cloudflare Live</code> or <code>Cached Mode</code>), WARP status badge, FastSync indicator, and the eight view tabs.</li>
              <li><strong>Workspace area:</strong> Split-pane or multi-table layout tailored to the active view.</li>
              <li><strong>Status bar:</strong> Shows transient action feedback, sync notices, and context-sensitive key hints.</li>
            </ul>
            <h2 id="command-palette">Universal Command Palette</h2>
            <p>Press <code>Ctrl+P</code> from anywhere to open the fuzzy command palette powered by <code>nucleo-matcher</code>. Use <code>Tab</code> / <code>Shift+Tab</code> to filter by command category (navigation, sync, themes, account actions, WARP controls) and <code>Enter</code> to execute.</p>
            <h2 id="multi-account">Multi-Account Profiles</h2>
            <p>Press <code>Ctrl+U</code> to open the Profile Switcher modal. You can switch between saved Cloudflare profiles at runtime without restarting <code>flareTUI</code>, or remove unused profiles (deletion of the last remaining profile is prevented).</p>
          `
        },
        {
          id: 'keybindings',
          title: 'Keyboard Shortcuts',
          lead: 'Complete keyboard reference across global navigation, modals, and view-specific operations.',
          html: `
            <h2 id="global-keys">Global Shortcuts</h2>
            <div class="docs-table-wrap">
              <table class="docs-table">
                <thead><tr><th>Key</th><th>Action</th></tr></thead>
                <tbody>
                  <tr><td><kbd>1</kbd> .. <kbd>8</kbd></td><td>Jump directly to view tab 1 through 8</td></tr>
                  <tr><td><kbd>Tab</kbd> / <kbd>Shift+Tab</kbd></td><td>Cycle forward or backward through tabs</td></tr>
                  <tr><td><kbd>j</kbd> / <kbd>k</kbd> or <kbd>&uarr;</kbd> / <kbd>&darr;</kbd></td><td>Move selection in active list or table</td></tr>
                  <tr><td><kbd>s</kbd></td><td>Switch focus between primary and secondary panes</td></tr>
                  <tr><td><kbd>/</kbd></td><td>Open search filter or Live Tail regex grep</td></tr>
                  <tr><td><kbd>Esc</kbd></td><td>Clear filter or close active modal/drawer</td></tr>
                  <tr><td><kbd>r</kbd></td><td>Force API refresh for active view</td></tr>
                  <tr><td><kbd>Ctrl+P</kbd></td><td>Open Universal Command Palette</td></tr>
                  <tr><td><kbd>Ctrl+U</kbd></td><td>Open Multi-Account Profile Switcher</td></tr>
                  <tr><td><kbd>a</kbd> / <kbd>Ctrl+A</kbd></td><td>Open Authentication modal</td></tr>
                  <tr><td><kbd>Ctrl+L</kbd></td><td>Log out active account session</td></tr>
                  <tr><td><kbd>?</kbd></td><td>Toggle in-app Keyboard Shortcuts overlay</td></tr>
                  <tr><td><kbd>q</kbd> / <kbd>Ctrl+C</kbd></td><td>Quit flareTUI</td></tr>
                </tbody>
              </table>
            </div>
            <h2 id="view-keys">View-Specific Shortcuts</h2>
            <div class="docs-table-wrap">
              <table class="docs-table">
                <thead><tr><th>Context</th><th>Key</th><th>Action</th></tr></thead>
                <tbody>
                  <tr><td>Zones &amp; DNS</td><td><kbd>n</kbd> / <kbd>e</kbd> / <kbd>d</kbd></td><td>Create, edit, or delete DNS record</td></tr>
                  <tr><td>Zones &amp; DNS</td><td><kbd>p</kbd></td><td>Toggle Cloudflare Proxy (Proxied / DNS Only)</td></tr>
                  <tr><td>Zones &amp; DNS</td><td><kbd>i</kbd> / <kbd>Enter</kbd></td><td>Open Zone Inspector (SSL, Dev Mode, Cache Purge)</td></tr>
                  <tr><td>Zones &amp; DNS</td><td><kbd>Shift+E</kbd></td><td>Export active zone to RFC 1035 BIND file</td></tr>
                  <tr><td>Workers</td><td><kbd>i</kbd></td><td>Inspect Worker routes, bindings, and compatibility flags</td></tr>
                  <tr><td>Workers</td><td><kbd>t</kbd> / <kbd>Enter</kbd></td><td>Attach WebSocket Live Tail to selected Worker</td></tr>
                  <tr><td>Pages</td><td><kbd>Enter</kbd> / <kbd>d</kbd></td><td>Open Deployments Drawer</td></tr>
                  <tr><td>Pages Drawer</td><td><kbd>r</kbd> / <kbd>l</kbd></td><td>Rollback production deployment / inspect build logs</td></tr>
                  <tr><td>D1 &amp; KV</td><td><kbd>Enter</kbd> / <kbd>i</kbd></td><td>Open D1 SQL Console or KV Key-Value Browser</td></tr>
                  <tr><td>Live Tail</td><td><kbd>Space</kbd> / <kbd>f</kbd> / <kbd>c</kbd></td><td>Pause/resume stream, toggle auto-follow, clear buffer</td></tr>
                  <tr><td>Security &amp; WAF</td><td><kbd>t</kbd> / <kbd>f</kbd></td><td>Switch sub-tab (Events, Rules, Analytics) / filter action</td></tr>
                  <tr><td>Security &amp; WAF</td><td><kbd>p</kbd> / <kbd>+</kbd> / <kbd>-</kbd></td><td>Toggle WAF rule active/paused or shift priority</td></tr>
                  <tr><td>Domains</td><td><kbd>n</kbd> / <kbd>a</kbd> / <kbd>l</kbd> / <kbd>p</kbd></td><td>Register domain / toggle auto-renew, lock, WHOIS privacy</td></tr>
                  <tr><td>Tunnels &amp; WARP</td><td><kbd>w</kbd> / <kbd>m</kbd></td><td>Toggle WARP connection / cycle mode (WARP &harr; DoH)</td></tr>
                </tbody>
              </table>
            </div>
          `
        }
      ]
    },
    {
      group: 'Feature Guides',
      items: [
        {
          id: 'zones-and-dns',
          title: 'Zones & DNS',
          lead: 'Manage zones, create or edit DNS records, toggle Cloudflare proxy, and export BIND zone files.',
          html: `
            <h2 id="dns-panes">Dual-Pane Explorer</h2>
            <p>Tab <code>1</code> displays your Cloudflare zones on the left and the selected zone's DNS records on the right. Press <code>s</code> to move focus between the zone list and the DNS table, and <code>/</code> to filter records by name, type, or content.</p>
            <h2 id="dns-mutations">Record Operations</h2>
            <ul>
              <li><strong>Create &amp; Edit:</strong> Press <code>n</code> to add a record or <code>e</code> to modify the selected record's content, TTL, and proxy flag.</li>
              <li><strong>Proxy Toggle:</strong> Press <code>p</code> on supported record types (<code>A</code>, <code>AAAA</code>, <code>CNAME</code>) to switch between Proxied and DNS Only.</li>
              <li><strong>Delete Guard:</strong> Press <code>d</code> to open a confirmation dialog before deleting a record.</li>
              <li><strong>Zone Inspector:</strong> Press <code>i</code> or <code>Enter</code> to cycle SSL modes, toggle Development Mode, or purge zone cache.</li>
              <li><strong>BIND Export:</strong> Press <code>Shift+E</code> to export the active zone's records to an RFC 1035 BIND zone file.</li>
            </ul>
          `
        },
        {
          id: 'workers-and-tail',
          title: 'Workers & Live Tail',
          lead: 'Inspect Worker scripts and bindings, and stream real-time logs over WebSockets.',
          html: `
            <h2 id="workers-inspector">Workers Inspector (Tab 2)</h2>
            <p>Lists deployed Workers scripts alongside their modified timestamps, compatibility dates, routes, and connected bindings (D1 databases, KV namespaces, R2 buckets, Queues, and environment secrets). Press <code>i</code> to open the detailed Worker Inspector modal.</p>
            <h2 id="live-tail">Real-Time Live Tail (Tab 5)</h2>
            <p>Press <code>t</code> or <code>Enter</code> on a Worker in Tab 2—or switch to Tab 5—to initiate a Cloudflare tail session and connect over WebSockets using the required <code>Sec-WebSocket-Protocol: trace-v1</code> subprotocol.</p>
            <ul>
              <li><strong>Regex Grep:</strong> Press <code>/</code> to filter incoming logs live by pattern.</li>
              <li><strong>Pause &amp; Follow:</strong> Press <code>Space</code> to pause/resume rendering without dropping buffered events, <code>f</code> to toggle auto-follow, and <code>c</code> to clear the log buffer.</li>
              <li><strong>Payload Inspection:</strong> Press <code>Enter</code> on any log line to inspect structured exceptions, headers, and raw JSON.</li>
            </ul>
          `
        },
        {
          id: 'pages',
          title: 'Cloudflare Pages',
          lead: 'Monitor Pages projects, inspect deployment build logs, and execute confirmed production rollbacks.',
          html: `
            <h2 id="pages-overview">Deployments &amp; Build Logs (Tab 3)</h2>
            <p>Select a Pages project and press <code>Enter</code> or <code>d</code> to open the Deployments Drawer showing production and preview environments, commit metadata, and build status.</p>
            <ul>
              <li><strong>Build Logs:</strong> Press <code>l</code> on a deployment to open the Build Logs viewer.</li>
              <li><strong>Production Rollback:</strong> Press <code>r</code> to trigger a production rollback, guarded by an interactive confirmation modal displaying target deployment details.</li>
            </ul>
          `
        },
        {
          id: 'storage',
          title: 'D1, KV & R2 Storage',
          lead: 'Query D1 SQLite databases, browse Workers KV namespaces, and explore R2 buckets.',
          html: `
            <h2 id="d1-console">D1 SQL Console</h2>
            <p>Select a D1 database in Tab 4 and press <code>Enter</code> or <code>i</code> to open the SQL Console. Includes a table schema sidebar, query presets, scrollable result grids, query history (<code>&uarr;</code>/<code>&darr;</code>), and execution timing metrics.</p>
            <h2 id="kv-r2">Workers KV &amp; R2 Object Storage</h2>
            <ul>
              <li><strong>Workers KV:</strong> Inspect namespace keys with prefix filtering (<code>/</code>) and formatted JSON value rendering.</li>
              <li><strong>R2 Storage:</strong> Browse R2 buckets and inspect object metadata in a multi-pane explorer.</li>
            </ul>
          `
        },
        {
          id: 'security-waf',
          title: 'WAF & Security Analytics',
          lead: 'Audit firewall events, toggle WAF rules, adjust rule priorities, and inspect threat analytics.',
          html: `
            <h2 id="security-subtabs">Sub-Tabs (Tab 6)</h2>
            <p>Press <code>t</code> inside the Security view to cycle between three sub-tabs:</p>
            <ul>
              <li><strong>Security Events:</strong> Filter events by action (<code>f</code>: Block, Managed Challenge, JS Challenge, Log) and press <code>Enter</code> or <code>i</code> to open the Event Inspector with Ray ID, ASN, client IP, and copy shortcuts.</li>
              <li><strong>WAF Rules:</strong> Toggle rules active or paused with <code>p</code> and shift execution priority with <code>+</code> / <code>-</code>.</li>
              <li><strong>Threat Analytics:</strong> View aggregated threat scores, action breakdowns, timeline sparklines, and top source countries and ASNs.</li>
            </ul>
          `
        },
        {
          id: 'domains-registrar',
          title: 'Domains & Registrar',
          lead: 'Manage Cloudflare Registrar domains, WHOIS privacy, DNSSEC, and zone onboarding.',
          html: `
            <h2 id="registrar-controls">Registrar Controls (Tab 7)</h2>
            <p>Inspect domain expiration dates, registrar status, nameservers, and WHOIS contact information.</p>
            <ul>
              <li><code>a</code> — Toggle domain auto-renewal</li>
              <li><code>l</code> — Toggle registrar transfer lock</li>
              <li><code>p</code> — Toggle WHOIS privacy protection</li>
              <li><code>n</code> / <code>c</code> — Open the Domain Registration &amp; Zone Onboarding modal</li>
            </ul>
          `
        },
        {
          id: 'tunnels-warp',
          title: 'Zero Trust Tunnels & WARP',
          lead: 'Monitor Cloudflare Tunnels, inspect ingress routing rules, and control local warp-cli.',
          html: `
            <h2 id="tunnels-dashboard">Tunnels &amp; Ingress Inspector (Tab 8)</h2>
            <p>View Zero Trust Cloudflare Tunnels with connection status, active replica counts, and configuration source. Selecting a tunnel displays its ingress routing table mapping hostnames and paths to origin services.</p>
            <h2 id="local-sidecars">Local WARP &amp; cloudflared Sidecars</h2>
            <p>The bottom-right panel detects local <code>warp-cli</code> and <code>cloudflared</code> binaries asynchronously with <code>--accept-tos</code> and timeout guards so the TUI never blocks on CLI prompts:</p>
            <ul>
              <li>Press <code>w</code> to connect or disconnect the local Cloudflare WARP client.</li>
              <li>Press <code>m</code> to cycle operating modes between <code>WARP</code> and <code>DoH</code>.</li>
              <li>The top header bar displays a live <code>WARP: ON / OFF</code> status indicator.</li>
            </ul>
          `
        }
      ]
    },
    {
      group: 'Configuration & Architecture',
      items: [
        {
          id: 'configuration',
          title: 'Configuration & Themes',
          lead: 'Configure profiles, FastSync intervals, environment variables, and color themes.',
          html: `
            <h2 id="config-file">Configuration File</h2>
            <p>Settings and profiles are persisted in TOML format at <code>~/.config/flaretui/config.toml</code> (or standard platform config directories resolved by <code>directories::ProjectDirs</code>). Override the path using <code>FLARE_CONFIG_PATH</code>.</p>
            <div class="docs-pre-wrap"><div class="docs-pre-header"><span>toml</span><button class="copy-btn" type="button" onclick="copyText('fast_sync = true\\nsync_interval_secs = 15\\nauto_sync_on_tab_change = true\\ntheme = \"Cloudflare Dark\"', this)"><span class="copy-label">Copy</span></button></div><pre><code>current_profile = "default"
theme = "Cloudflare Dark"
fast_sync = true
sync_interval_secs = 15
auto_sync_on_tab_change = true
default_tab = 0</code></pre></div>
            <h2 id="themes">Built-in Themes</h2>
            <p>Switch themes at runtime from the Command Palette (<code>Ctrl+P</code> &rarr; <code>Theme: ...</code>):</p>
            <ul>
              <li><code>Cloudflare Dark</code> (default)</li>
              <li><code>Catppuccin Mocha</code></li>
              <li><code>Tokyo Night</code></li>
              <li><code>Nord</code></li>
            </ul>
          `
        },
        {
          id: 'architecture',
          title: 'Architecture & SQLite Cache',
          lead: 'How the Tokio event loop, Cloudflare REST/WebSocket client, and SQLite cache work together.',
          html: `
            <h2 id="async-pipeline">Event &amp; Action Pipeline</h2>
            <p><code>flareTUI</code> separates terminal rendering from network and disk I/O using a Tokio MPSC action channel. Crossterm keyboard/resize events and background API responses dispatch <code>Action</code> variants into the central <code>App</code> state machine, while <code>ratatui</code> redraws frames cleanly with a panic hook that restores raw terminal mode on unexpected exits.</p>
            <h2 id="sqlite-cache">SQLite Cache &amp; Offline Behavior</h2>
            <p>On startup, <code>CacheDb</code> opens <code>~/.cache/flaretui/cache.db</code> (falling back to an in-memory SQLite database if disk I/O fails). Stored tables include <code>zones</code>, <code>dns_records</code>, <code>workers</code>, <code>worker_bindings</code>, <code>pages_projects</code>, <code>d1_databases</code>, <code>kv_namespaces</code>, <code>r2_buckets</code>, <code>security_events</code>, <code>waf_rules</code>, <code>registrar_domains</code>, <code>tunnels</code>, and <code>tunnel_ingress_rules</code>.</p>
            <ul>
              <li><strong>Offline-capable:</strong> Browsing, filtering, and inspecting previously synced resources work without network access.</li>
              <li><strong>Network-required:</strong> Mutating records, running D1 SQL queries, reading live KV/R2 values, streaming Live Tail logs, and refreshing API state require connectivity to <code>api.cloudflare.com</code>.</li>
            </ul>
          `
        }
      ]
    },
    {
      group: 'Troubleshooting & Development',
      items: [
        {
          id: 'troubleshooting',
          title: 'Troubleshooting',
          lead: 'Diagnose authentication errors, Live Tail WebSocket rejections, WARP CLI hangs, and cache issues.',
          html: `
            <h2 id="auth-errors">HTTP 401 / 403 Authentication Errors</h2>
            <p>If specific views (such as D1 Databases or WAF Rules) return authorization errors, ensure your API token or OAuth session includes the required account/zone scopes (including <code>d1:write</code> for D1 queries). Re-authenticate via <code>Ctrl+A</code> or clear the session with <code>Ctrl+L</code>.</p>
            <h2 id="tail-406">Live Tail WebSocket Errors</h2>
            <p>Cloudflare Workers Live Tail requires the <code>trace-v1</code> WebSocket subprotocol and an authenticated session. <code>flareTUI</code> negotiates <code>Sec-WebSocket-Protocol: trace-v1</code> automatically and blocks unauthenticated tail attach attempts.</p>
            <h2 id="warp-hang">WARP CLI Terms of Service Prompt</h2>
            <p>Modern <code>warp-cli</code> versions prompt interactively to accept Terms of Service on standard input. <code>flareTUI</code> passes <code>--accept-tos</code> with <code>Stdio::null()</code> and timeout guards. If running commands manually in your terminal, use:</p>
            <div class="docs-pre-wrap"><div class="docs-pre-header"><span>bash</span><button class="copy-btn" type="button" onclick="copyText('warp-cli --accept-tos status', this)"><span class="copy-label">Copy</span></button></div><pre><code>warp-cli --accept-tos status</code></pre></div>
            <h2 id="reset-cache">Resetting the Local Cache</h2>
            <p>If cached state becomes stale or corrupted, remove <code>~/.cache/flaretui/cache.db</code> and restart <code>flareTUI</code> to trigger a clean sync.</p>
          `
        },
        {
          id: 'development',
          title: 'Development & Testing',
          lead: 'Build instructions, test suite verification, code formatting, and release workflow.',
          html: `
            <h2 id="dev-checks">Running Tests and Lints</h2>
            <p>The test suite contains 127 unit tests covering OAuth PKCE, SQLite caching, responsive modal bounds, command palette matching, security analytics, and app state transitions. Test config writes are isolated to a temporary directory.</p>
            <div class="docs-pre-wrap"><div class="docs-pre-header"><span>bash</span><button class="copy-btn" type="button" onclick="copyText('cargo test && cargo fmt --check && cargo clippy --all-targets', this)"><span class="copy-label">Copy</span></button></div><pre><code>cargo test
cargo fmt --check
cargo clippy --all-targets</code></pre></div>
            <h2 id="release-matrix">Release Automation</h2>
            <p>Pushing a <code>v*</code> tag triggers <code>.github/workflows/release.yml</code>, building release archives and SHA256 checksums for Linux (<code>x86_64</code>, <code>aarch64</code>), macOS (<code>x86_64</code>, <code>aarch64</code>), and Windows (<code>x86_64-pc-windows-msvc</code>).</p>
            <h2 id="license">License</h2>
            <p><code>flareTUI</code> is dual-licensed under the <a href="https://github.com/KidusAlemayehu/flareTUI/blob/main/LICENSE-MIT" target="_blank" rel="noopener noreferrer">MIT License</a> and <a href="https://github.com/KidusAlemayehu/flareTUI/blob/main/LICENSE-APACHE" target="_blank" rel="noopener noreferrer">Apache License, Version 2.0</a>, at your option.</p>
          `
        }
      ]
    }
  ];

  const flatItems = [];
  DOC_SECTIONS.forEach((sec) => {
    sec.items.forEach((item) => {
      flatItems.push({ ...item, group: sec.group });
    });
  });

  const sidebarNav = document.getElementById('docs-sidebar-nav');
  const searchInput = document.getElementById('docs-search');
  const contentEl = document.getElementById('docs-content');
  const breadcrumbsEl = document.getElementById('docs-breadcrumbs');
  const tocListEl = document.getElementById('docs-toc-list');
  const pagerEl = document.getElementById('docs-pager');
  const sidebarEl = document.getElementById('docs-sidebar');
  const sidebarToggle = document.getElementById('docs-sidebar-toggle');

  let activeId = 'overview';

  function renderSidebar(filterText = '') {
    const query = filterText.trim().toLowerCase();
    let html = '';
    let matchCount = 0;

    DOC_SECTIONS.forEach((sec) => {
      const matched = sec.items.filter((item) => {
        if (!query) return true;
        return (
          item.title.toLowerCase().includes(query) ||
          item.lead.toLowerCase().includes(query) ||
          sec.group.toLowerCase().includes(query) ||
          item.html.toLowerCase().includes(query)
        );
      });

      if (matched.length > 0) {
        matchCount += matched.length;
        html += `<div class="sidebar-group"><div class="sidebar-group-title">${sec.group}</div><ul class="sidebar-links">`;
        matched.forEach((item) => {
          const isActive = item.id === activeId ? ' active' : '';
          html += `<li><button type="button" class="sidebar-link${isActive}" data-doc-id="${item.id}">${item.title}</button></li>`;
        });
        html += `</ul></div>`;
      }
    });

    if (matchCount === 0) {
      html = `<p class="no-results">No documentation pages match "${filterText.replace(/</g, '&lt;')}".</p>`;
    }

    sidebarNav.innerHTML = html;
    sidebarNav.querySelectorAll('.sidebar-link').forEach((btn) => {
      btn.addEventListener('click', () => {
        loadDoc(btn.getAttribute('data-doc-id'), true);
        if (sidebarEl) sidebarEl.classList.remove('open');
      });
    });
  }

  function buildToc() {
    const headings = contentEl.querySelectorAll('h2, h3');
    if (headings.length === 0) {
      tocListEl.innerHTML = '';
      return;
    }
    let tocHtml = '';
    headings.forEach((h) => {
      if (!h.id) {
        h.id = h.textContent.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');
      }
      const cls = h.tagName === 'H3' ? ' class="toc-h3"' : '';
      tocHtml += `<li${cls}><a href="#${h.id}">${h.textContent}</a></li>`;
    });
    tocListEl.innerHTML = tocHtml;
  }

  function loadDoc(id, updateHash = false) {
    const idx = flatItems.findIndex((item) => item.id === id);
    const doc = idx >= 0 ? flatItems[idx] : flatItems[0];
    const resolvedIdx = idx >= 0 ? idx : 0;
    activeId = doc.id;

    if (updateHash) {
      history.replaceState(null, '', '#' + doc.id);
    }

    breadcrumbsEl.innerHTML = `<a href="index.html">flareTUI</a> <span>/</span> <span>${doc.group}</span> <span>/</span> <span class="current">${doc.title}</span>`;
    contentEl.innerHTML = `<h1>${doc.title}</h1><p class="docs-lead">${doc.lead}</p>${doc.html}`;
    document.title = `${doc.title} — flareTUI Documentation`;

    buildToc();
    renderSidebar(searchInput ? searchInput.value : '');

    // Prev / Next pager
    const prev = resolvedIdx > 0 ? flatItems[resolvedIdx - 1] : null;
    const next = resolvedIdx < flatItems.length - 1 ? flatItems[resolvedIdx + 1] : null;
    let pagerHtml = '';
    if (prev) {
      pagerHtml += `<button type="button" class="pager-btn prev" data-doc-id="${prev.id}"><span class="pager-label">&larr; Previous</span><span class="pager-title">${prev.title}</span></button>`;
    }
    if (next) {
      pagerHtml += `<button type="button" class="pager-btn next" data-doc-id="${next.id}"><span class="pager-label">Next &rarr;</span><span class="pager-title">${next.title}</span></button>`;
    }
    pagerEl.innerHTML = pagerHtml;
    pagerEl.querySelectorAll('.pager-btn').forEach((btn) => {
      btn.addEventListener('click', () => {
        loadDoc(btn.getAttribute('data-doc-id'), true);
        window.scrollTo({ top: 0, behavior: 'auto' });
      });
    });
  }

  document.addEventListener('DOMContentLoaded', () => {
    const initialHash = window.location.hash ? window.location.hash.slice(1) : 'overview';
    loadDoc(initialHash, false);

    if (searchInput) {
      searchInput.addEventListener('input', (e) => {
        renderSidebar(e.target.value);
      });
    }

    document.addEventListener('keydown', (e) => {
      if (e.key === '/' && document.activeElement !== searchInput && !e.metaKey && !e.ctrlKey) {
        e.preventDefault();
        if (searchInput) searchInput.focus();
      } else if (e.key === 'Escape' && sidebarEl && sidebarEl.classList.contains('open')) {
        sidebarEl.classList.remove('open');
      }
    });

    if (sidebarToggle && sidebarEl) {
      sidebarToggle.addEventListener('click', () => {
        const isOpen = sidebarEl.classList.toggle('open');
        sidebarToggle.setAttribute('aria-expanded', String(isOpen));
      });
    }
  });
})();
