# ZeeCRM

CRM demo portofolio — **Rust + Leptos + WebAssembly** (bukan React).
Customer Journeys, pipeline Opportunities, Leads/pelanggan, Calendar follow-up,
Cases + SLA, Reports, Quotes. Data dummy Indonesia, label demo, tanpa backend.

Tema: abu muda `#E4E4E4`, kartu putih membulat besar, hitam `#10141A`,
biru `#83A2DB`, merah muda `#CE6969`, font Inter.

## Jalankan lokal
```powershell
rustup target add wasm32-unknown-unknown
cargo install trunk
trunk serve
```
Buka http://127.0.0.1:8080

## Deploy GitHub Pages
1. Buat repo publik `zeecrm` di github.com/new
2. Push folder ini ke repo tersebut (branch main)
3. Settings → Pages → Source: GitHub Actions
4. Workflow `.github/workflows/pages.yml` build Trunk dan deploy otomatis
5. Live di https://rezipn.github.io/zeecrm/

## Revisi visual Customer Journeys
Dashboard direvisi mengikuti prompt referensi detail (token warna, panel notch
avatar, konektor SVG, tiles miring, donut, mobile 3 layar, tema terang/gelap),
tetap **Rust Leptos WebAssembly** — bukan React. Nama/logo ZeeCRM orisinal,
avatar inisial berwarna, data dummy.
