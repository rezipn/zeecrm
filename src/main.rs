use leptos::prelude::*;

#[derive(Clone, Debug)]
struct Customer { id: usize, name: &'static str, company: &'static str, city: &'static str, segment: &'static str, value: &'static str, status: &'static str, owner: &'static str, color: &'static str }
#[derive(Clone, Debug)]
struct Opp { id: usize, title: &'static str, company: &'static str, amount: i64, stage: usize, prob: i32, owner: &'static str }
#[derive(Clone, Debug)]
struct Case { id: usize, title: &'static str, company: &'static str, priority: &'static str, status: &'static str, assignee: &'static str, sla: &'static str }

fn customers() -> Vec<Customer> { vec![
 Customer{id:1,name:"Sari Wulandari",company:"PT Nusantara Garment",city:"Semarang",segment:"Manufaktur",value:"Rp184 jt",status:"Aktif",owner:"Rezi",color:"#83A2DB"},
 Customer{id:2,name:"Budi Santoso",company:"CV Berkah Logistik",city:"Demak",segment:"Logistik",value:"Rp96 jt",status:"Aktif",owner:"Nadia",color:"#CE6969"},
 Customer{id:3,name:"Rina Amelia",company:"PT Sinar Retailindo",city:"Surabaya",segment:"Retail",value:"Rp142 jt",status:"Follow-up",owner:"Rezi",color:"#E8B86D"},
 Customer{id:4,name:"Andi Pratama",company:"PT Arunika Foods",city:"Yogyakarta",segment:"F&B",value:"Rp78 jt",status:"Baru",owner:"Dimas",color:"#7FBF9E"},
 Customer{id:5,name:"Maya Kusuma",company:"Klinik Sehat Bersama",city:"Solo",segment:"Kesehatan",value:"Rp121 jt",status:"Aktif",owner:"Nadia",color:"#B49AD9"},
 Customer{id:6,name:"Fajar Nugroho",company:"PT Delta Konstruksi",city:"Jakarta",segment:"Konstruksi",value:"Rp210 jt",status:"Berisiko",owner:"Rezi",color:"#10141A"},
 Customer{id:7,name:"Intan Permata",company:"Toko Berkah Jaya",city:"Kudus",segment:"Retail",value:"Rp54 jt",status:"Follow-up",owner:"Dimas",color:"#83A2DB"},
 Customer{id:8,name:"Rudi Hartono",company:"PT Mega Distribusi",city:"Semarang",segment:"Distribusi",value:"Rp167 jt",status:"Aktif",owner:"Nadia",color:"#CE6969"},
]}
fn opps() -> Vec<Opp> { vec![
 Opp{id:1,title:"ERP Produksi & Gudang",company:"PT Nusantara Garment",amount:185,stage:2,prob:65,owner:"Rezi"},
 Opp{id:2,title:"HRIS Absensi + Payroll",company:"PT Sinar Retailindo",amount:120,stage:1,prob:40,owner:"Nadia"},
 Opp{id:3,title:"Dashboard Logistik",company:"CV Berkah Logistik",amount:75,stage:3,prob:80,owner:"Rezi"},
 Opp{id:4,title:"CRM Sales Pipeline",company:"PT Mega Distribusi",amount:95,stage:0,prob:20,owner:"Dimas"},
 Opp{id:5,title:"Sistem Klinik & Antrean",company:"Klinik Sehat Bersama",amount:88,stage:2,prob:60,owner:"Nadia"},
 Opp{id:6,title:"Website + Katalog B2B",company:"PT Arunika Foods",amount:45,stage:4,prob:100,owner:"Rezi"},
 Opp{id:7,title:"Aplikasi Order Distributor",company:"Toko Berkah Jaya",amount:38,stage:1,prob:35,owner:"Dimas"},
 Opp{id:8,title:"Integrasi Invoice & Pajak",company:"PT Delta Konstruksi",amount:140,stage:3,prob:75,owner:"Rezi"},
]}
fn cases() -> Vec<Case> { vec![
 Case{id:101,title:"Export Excel rekap lambat",company:"PT Nusantara Garment",priority:"Tinggi",status:"Proses",assignee:"Rezi",sla:"2 jam"},
 Case{id:102,title:"User baru tidak bisa login",company:"PT Sinar Retailindo",priority:"Sedang",status:"Baru",assignee:"Nadia",sla:"4 jam"},
 Case{id:103,title:"Minta tambah kolom laporan",company:"CV Berkah Logistik",priority:"Rendah",status:"Menunggu",assignee:"Dimas",sla:"1 hari"},
 Case{id:104,title:"Data stok tidak sinkron",company:"PT Mega Distribusi",priority:"Tinggi",status:"Proses",assignee:"Rezi",sla:"1 jam"},
 Case{id:105,title:"Training admin cabang",company:"Klinik Sehat Bersama",priority:"Sedang",status:"Terjadwal",assignee:"Nadia",sla:"Besok"},
 Case{id:106,title:"Reset akses supervisor",company:"PT Arunika Foods",priority:"Rendah",status:"Selesai",assignee:"Dimas",sla:"Selesai"},
]}
const STAGES: [&str;5] = ["Lead","Qualified","Proposal","Negosiasi","Won"];
fn initials(n:&str)->String{ n.split_whitespace().take(2).filter_map(|w|w.chars().next()).collect() }
fn money(v:i64)->String{ format!("Rp{} jt", v) }

#[component]
fn Avatar(name:&'static str, color:&'static str, small:bool) -> impl IntoView {
    let cls = if small {"avatar sm"} else {"avatar"};
    view!{ <span class=cls style=format!("background:{}",color)>{initials(name)}</span> }
}

#[component]
fn App() -> impl IntoView {
    let page = RwSignal::new("landing".to_string());
    let cust = RwSignal::new(customers());
    let opp = RwSignal::new(opps());
    let case_list = RwSignal::new(cases());
    let query = RwSignal::new(String::new());
    let selected = RwSignal::new(None::<usize>);
    let toast = RwSignal::new(String::new());
    let new_name = RwSignal::new(String::new());
    let new_company = RwSignal::new(String::new());

    let go = move |p:&str| { let p=p.to_string(); move |_| page.set(p.clone()) };
    let nav = [("journeys","Relationship"),("opportunities","Opportunities"),("leads","Leads"),("calendar","Calendar"),("cases","Cases"),("reports","Reports"),("quotes","Quotes")];

    view!{
    <div class="shell">
      {move || if page.get()=="landing" {
        view!{
        <main class="landing">
          <header class="l-nav">
            <div class="logo"><span class="logo-mark">"Z"</span><b>"Zee"</b>"CRM"</div>
            <nav><span>"Relationship"</span><span>"Opportunities"</span><span>"Cases"</span><span>"Reports"</span></nav>
            <button class="btn dark" on:click=go("journeys")>"Coba Demo"</button>
          </header>
          <section class="hero">
            <span class="pill">"DEMO PORTFOLIO · DATA DUMMY · RUST + WEBASSEMBLY"</span>
            <h1>"Customer Journeys,"<br/>"tanpa pelanggan hilang di tengah jalan."</h1>
            <p>"ZeeCRM menyatukan leads, pipeline peluang, cases, kalender follow-up, quotes, dan laporan dalam satu alur yang jelas — dari case masuk sampai pelanggan puas."</p>
            <div class="hero-cta">
              <button class="btn dark big" on:click=go("journeys")>"Masuk Dashboard Demo →"</button>
              <button class="btn ghost big" on:click=go("opportunities")>"Lihat Pipeline"</button>
            </div>
            <div class="hero-stats">
              <div><b>"8"</b><span>"Pelanggan dummy"</span></div>
              <div><b>"Rp786 jt"</b><span>"Pipeline peluang"</span></div>
              <div><b>"6"</b><span>"Cases aktif"</span></div>
              <div><b>"Rust"</b><span>"Leptos + WASM"</span></div>
            </div>
          </section>
          <section class="hero-board">
            <div class="board-head"><b>"Customer Journeys"</b><span class="pill blue">"Live demo"</span></div>
            <div class="journey-row">
              {["Case Allocation","Issue Identification","Technical Resolution","New Tasks"].into_iter().enumerate().map(|(i,t)| view!{
                <div class="journey-col" style=format!("animation-delay:{}ms",i*120)>
                  <div class="j-card"><Avatar name="Sari Wulandari" color="#83A2DB" small=true/><p>{t}</p><span class="check">"✓"</span></div>
                  <div class="j-card dim"><Avatar name="Budi Santoso" color="#CE6969" small=true/><p>"Follow-up terjadwal"</p><span class="check">"◷"</span></div>
                  <label>{t}</label>
                </div>
              }).collect_view()}
            </div>
          </section>
          <section class="features">
            {[("Pipeline Peluang","Tahap Lead sampai Won, nilai dan probabilitas selalu terlihat."),("Cases & SLA","Tiket pelanggan dengan prioritas, penugasan, dan target respons."),("Quotes Cepat","Penawaran rapi dari peluang, siap dikirim ke pelanggan."),("Laporan Jelas","Grafik pipeline, cases, dan performa follow-up.")].into_iter().map(|(t,d)| view!{
              <article class="feature"><h3>{t}</h3><p>{d}</p></article>
            }).collect_view()}
          </section>
          <footer class="l-foot"><b>"ZeeCRM"</b><span>"Custom CRM mulai dari kebutuhan timmu · Semarang / remote · Data dummy"</span>
          <button class="btn dark" on:click=go("journeys")>"Coba Demo"</button></footer>
        </main>}.into_any()
      } else {
        view!{
        <div class="app">
          <aside class="rail">
            <button title="Kembali" on:click=go("landing")>"‹"</button>
            <button title="Relationship" on:click=go("journeys")>"◎"</button>
            <button title="Opportunities" on:click=go("opportunities")>"↗"</button>
            <button title="Leads" on:click=go("leads")>"♟"</button>
            <button title="Calendar" on:click=go("calendar")>"▦"</button>
            <button title="Cases" on:click=go("cases")>"✉"</button>
            <button title="Reports" on:click=go("reports")>"▥"</button>
            <button title="Quotes" on:click=go("quotes")>"❝"</button>
          </aside>
          <main class="main">
            <header class="topbar">
              <div class="logo"><span class="logo-mark">"Z"</span><b>"Zee"</b>"CRM"</div>
              <nav class="topnav">
                {nav.into_iter().map(|(p,label)| {
                  let active = move || page.get()==p;
                  view!{ <button class:active=active on:click=go(p)>{label}</button> }
                }).collect_view()}
              </nav>
              <div class="top-actions">
                <input class="search" placeholder="Cari pelanggan, peluang, case…" prop:value=move||query.get()
                  on:input=move|ev| query.set(event_target_value(&ev))/>
                <span class="icon-btn">"✉"<i></i></span><span class="icon-btn">"🔔"<i></i></span>
                <Avatar name="Rezi Palifta" color="#10141A" small=true/>
              </div>
            </header>

            {move || match page.get().as_str() {
              "opportunities" => view!{
                <section class="page">
                  <div class="page-head"><div><h1>"Opportunities"</h1><p>"Pipeline penjualan — geser tahap dengan tombol, nilai total Rp786 jt (dummy)."</p></div>
                  <span class="pill blue">"8 peluang"</span></div>
                  <div class="pipeline">
                    {STAGES.into_iter().enumerate().map(|(si,stage)| view!{
                      <div class="pipe-col">
                        <header><b>{stage}</b><span>{move || opp.get().iter().filter(|o|o.stage==si).count()}</span></header>
                        {move || opp.get().into_iter().filter(|o|o.stage==si).map(|o| {
                          let id=o.id;
                          view!{ <article class="opp-card">
                            <b>{o.title}</b><span>{o.company}</span>
                            <div class="opp-meta"><strong>{money(o.amount)}</strong><em>{format!("{}%",o.prob)}</em></div>
                            <div class="meter"><i style=format!("width:{}%",o.prob)></i></div>
                            <div class="opp-actions">
                              <button disabled=si==0 on:click=move|_| opp.update(|v| if let Some(x)=v.iter_mut().find(|x|x.id==id){x.stage=x.stage.saturating_sub(1)})>"←"</button>
                              <small>{o.owner}</small>
                              <button disabled=si==4 on:click=move|_| { opp.update(|v| if let Some(x)=v.iter_mut().find(|x|x.id==id){x.stage=(x.stage+1).min(4); if x.stage==4{x.prob=100}}); toast.set("Tahap peluang diperbarui (demo)".into()); }>"→"</button>
                            </div>
                          </article> }
                        }).collect_view()}
                      </div>
                    }).collect_view()}
                  </div>
                </section>}.into_any(),
              "leads" => view!{
                <section class="page">
                  <div class="page-head"><div><h1>"Leads & Pelanggan"</h1><p>"Database pelanggan dummy Indonesia. Klik kartu untuk detail, tambah pelanggan baru di kanan."</p></div></div>
                  <div class="split">
                    <div class="cust-grid">
                      {move || { let q=query.get().to_lowercase(); cust.get().into_iter().filter(|c| q.is_empty()||c.name.to_lowercase().contains(&q)||c.company.to_lowercase().contains(&q)).map(|c| {
                        let id=c.id;
                        view!{ <article class="cust-card" on:click=move|_| selected.set(Some(id))>
                          <Avatar name=c.name color=c.color small=false/>
                          <div><b>{c.name}</b><span>{c.company}</span><small>{format!("{} · {}",c.city,c.segment)}</small></div>
                          <div class="cust-side"><strong>{c.value}</strong><em class=format!("status {}",c.status)>{c.status}</em></div>
                        </article> }
                      }).collect_view() }}
                    </div>
                    <aside class="panel form-panel">
                      <h3>"Tambah Pelanggan"</h3>
                      <label>"Nama"<input placeholder="Nama kontak" prop:value=move||new_name.get() on:input=move|ev|new_name.set(event_target_value(&ev))/></label>
                      <label>"Perusahaan"<input placeholder="Nama perusahaan" prop:value=move||new_company.get() on:input=move|ev|new_company.set(event_target_value(&ev))/></label>
                      <button class="btn dark" on:click=move|_| {
                        if new_name.get().trim().is_empty() { toast.set("Isi nama dulu ya".into()); return; }
                        let n = Box::leak(new_name.get().into_boxed_str()) as &'static str;
                        let co = Box::leak(if new_company.get().trim().is_empty(){"Perusahaan Baru".to_string()}else{new_company.get()}.into_boxed_str()) as &'static str;
                        cust.update(|v| { let id=v.len()+1; v.push(Customer{id,name:n,company:co,city:"Semarang",segment:"Baru",value:"Rp0",status:"Baru",owner:"Rezi",color:"#83A2DB"}); });
                        new_name.set(String::new()); new_company.set(String::new());
                        toast.set("Pelanggan dummy ditambahkan".into());
                      }>"Simpan Pelanggan"</button>
                      <p class="hint">"Data hanya di sesi demo ini, tidak dikirim ke server."</p>
                    </aside>
                  </div>
                </section>}.into_any(),
              "calendar" => view!{
                <section class="page">
                  <div class="page-head"><div><h1>"Calendar Follow-up"</h1><p>"Jadwal follow-up, demo, dan penagihan quote minggu ini."</p></div></div>
                  <div class="cal-grid">
                    {[("Senin","Demo ERP","PT Nusantara Garment","09.00"),("Senin","Follow-up quote","PT Mega Distribusi","13.30"),("Selasa","Training admin","Klinik Sehat Bersama","10.00"),("Rabu","Call discovery","PT Arunika Foods","11.00"),("Kamis","Review SLA cases","PT Sinar Retailindo","09.30"),("Jumat","Closing meeting","CV Berkah Logistik","14.00")].into_iter().map(|(d,t,c,h)| view!{
                      <article class="cal-card"><span>{d}</span><b>{t}</b><p>{c}</p><em>{h}" WIB"</em></article>
                    }).collect_view()}
                  </div>
                  <div class="panel dark-panel"><h3>"Allocate to Resolution Team"</h3><p>"3 follow-up berisiko lewat SLA minggu ini — prioritaskan PT Delta Konstruksi dan PT Mega Distribusi."</p></div>
                </section>}.into_any(),
              "cases" => view!{
                <section class="page">
                  <div class="page-head"><div><h1>"Cases"</h1><p>"Tiket pelanggan dengan prioritas, penugasan, dan SLA."</p></div><span class="pill pink">"2 prioritas tinggi"</span></div>
                  <div class="case-list">
                    {move || case_list.get().into_iter().map(|c| { let id=c.id; view!{
                      <article class="case-card">
                        <span class="case-id">{format!("#{}",c.id)}</span>
                        <div><b>{c.title}</b><span>{c.company}</span></div>
                        <em class=format!("prio {}",c.priority)>{c.priority}</em>
                        <span class="assignee">{c.assignee}</span><span class="sla">"SLA "{c.sla}</span>
                        <button class="btn ghost" on:click=move|_| { case_list.update(|v| if let Some(x)=v.iter_mut().find(|x|x.id==id){x.status="Selesai"}); toast.set("Case ditandai selesai (demo)".into()); }>{move || case_list.get().iter().find(|x|x.id==id).map(|x|x.status).unwrap_or("")}</button>
                      </article> }}).collect_view()}
                  </div>
                </section>}.into_any(),
              "reports" => view!{
                <section class="page">
                  <div class="page-head"><div><h1>"Reports"</h1><p>"Ringkasan pipeline, cases, dan aktivitas follow-up (dummy)."</p></div></div>
                  <div class="kpis">
                    <div><span>"Pipeline"</span><b>"Rp786 jt"</b><small>"+18% bulan ini"</small></div>
                    <div><span>"Won"</span><b>"Rp45 jt"</b><small>"1 peluang"</small></div>
                    <div><span>"Cases aktif"</span><b>"5"</b><small>"2 prioritas tinggi"</small></div>
                    <div><span>"Follow-up"</span><b>"92%"</b><small>"tepat waktu"</small></div>
                  </div>
                  <div class="split">
                    <div class="panel"><h3>"Pipeline per Tahap"</h3>
                      {STAGES.into_iter().enumerate().map(|(i,s)| { let w=[18,32,55,78,100][i]; view!{
                        <div class="bar-row"><span>{s}</span><div class="bar"><i style=format!("width:{}%",w)></i></div><b>{format!("{}%",w)}</b></div> }}).collect_view()}
                    </div>
                    <div class="panel"><h3>"Cases per Prioritas"</h3>
                      <div class="donut-wrap"><div class="donut"></div><ul><li><i class="dot blue"></i>"Sedang 2"</li><li><i class="dot pink"></i>"Tinggi 2"</li><li><i class="dot grey"></i>"Rendah 2"</li></ul></div>
                    </div>
                  </div>
                </section>}.into_any(),
              "quotes" => view!{
                <section class="page">
                  <div class="page-head"><div><h1>"Quotes"</h1><p>"Penawaran dari peluang aktif, siap kirim dan follow-up."</p></div></div>
                  <div class="quote-grid">
                    {[("Q-2026-018","PT Nusantara Garment","ERP Produksi & Gudang","Rp185 jt","Terkirim"),("Q-2026-017","CV Berkah Logistik","Dashboard Logistik","Rp75 jt","Negosiasi"),("Q-2026-016","PT Arunika Foods","Website + Katalog B2B","Rp45 jt","Disetujui"),("Q-2026-015","PT Delta Konstruksi","Integrasi Invoice & Pajak","Rp140 jt","Draft")].into_iter().map(|(no,co,t,v,s)| view!{
                      <article class="quote-card"><span>{no}</span><b>{t}</b><p>{co}</p><div><strong>{v}</strong><em>{s}</em></div>
                      <button class="btn ghost" on:click=move|_| toast.set("Quote demo siap dikirim via WhatsApp/email".into())>"Kirim Quote"</button></article>
                    }).collect_view()}
                  </div>
                </section>}.into_any(),
              _ => view!{
                <section class="page">
                  <div class="page-head"><div><h1>"Customer Journeys"</h1><p>"Alur case pelanggan dari alokasi sampai tugas baru, seperti papan kerja tim."</p></div>
                  <div class="avatar-stack">{customers().into_iter().take(8).map(|c| view!{<Avatar name=c.name color=c.color small=true/>}).collect_view()}</div></div>
                  <div class="journey-board">
                    {[
                      ("Case Allocation", vec![("Sari Wulandari","#83A2DB","Allocate Case to User!"),("Budi Santoso","#CE6969","Acknowledge Case receipt to customer!")]),
                      ("Issue Identification", vec![("Rina Amelia","#E8B86D","Identify Issue Category"),("Andi Pratama","#7FBF9E","Identify Issue Severity"),("Maya Kusuma","#B49AD9","Allocate to Resolution Team")]),
                      ("Technical Resolution", vec![("Fajar Nugroho","#10141A","Estimate Resolution Time"),("Intan Permata","#83A2DB","Advise Customer of Resolution Estimate")]),
                    ].into_iter().enumerate().map(|(i,(title,items))| view!{
                      <div class="journey-col" style=format!("animation-delay:{}ms",i*130)>
                        {items.into_iter().map(|(n,col,t)| view!{
                          <div class="j-card"><Avatar name=n color=col small=true/><p>{t}</p><span class="check">"✓"</span></div>
                        }).collect_view()}
                        <label>{title}</label>
                      </div>
                    }).collect_view()}
                    <div class="journey-col tasks">
                      <div class="task-grid">
                        <div class="task black">"Request Processing"</div><div class="task">"Problem Resolution"</div>
                        <div class="task">"Customer Communication"</div><div class="task">"Testing and Verification"</div>
                        <div class="task">"Customer Notification"</div><div class="task">"Customer Satisfaction"</div>
                      </div><label>"New Tasks"</label>
                    </div>
                  </div>
                  <div class="split">
                    <div class="panel"><h3>"Suggested Knowledge"</h3>
                      <table><thead><tr><th>"Subject"</th><th>"Status"</th><th>"Assigned"</th></tr></thead>
                      <tbody>
                        <tr><td>"Panduan export laporan"</td><td><em class="status Aktif">"Executed"</em></td><td>"Rezi"</td></tr>
                        <tr><td>"SOP follow-up quote"</td><td><em class="status Follow-up">"Scheduled"</em></td><td>"Nadia"</td></tr>
                        <tr><td>"Template WhatsApp SLA"</td><td><em class="status Aktif">"Executed"</em></td><td>"Dimas"</td></tr>
                      </tbody></table>
                    </div>
                    <div class="panel"><h3>"Support Ticket Journey"</h3>
                      <div class="ticket-rings"><div class="ring blue"><b>"5"</b><span>"Executed"</span></div><div class="ring pink"><b>"7"</b><span>"Active"</span></div></div>
                    </div>
                  </div>
                </section>}.into_any(),
            }}
          </main>
          <nav class="bottom-nav">
            {[("journeys","◎","Journey"),("opportunities","↗","Pipeline"),("leads","♟","Leads"),("cases","✉","Cases"),("reports","▥","Reports")].into_iter().map(|(p,icon,label)| {
              let active=move||page.get()==p;
              view!{<button class:active=active on:click=go(p)><span>{icon}</span>{label}</button>}
            }).collect_view()}
          </nav>
        </div>}.into_any()
      }}

      {move || selected.get().and_then(|id| cust.get().into_iter().find(|c|c.id==id)).map(|c| view!{
        <div class="drawer-backdrop" on:click=move|_| selected.set(None)>
          <aside class="drawer" on:click=move|ev| ev.stop_propagation()>
            <button class="close" on:click=move|_| selected.set(None)>"✕"</button>
            <Avatar name=c.name color=c.color small=false/>
            <h2>{c.name}</h2><p>{c.company}</p>
            <dl>
              <div><dt>"Kota"</dt><dd>{c.city}</dd></div>
              <div><dt>"Segmen"</dt><dd>{c.segment}</dd></div>
              <div><dt>"Nilai"</dt><dd>{c.value}</dd></div>
              <div><dt>"Status"</dt><dd>{c.status}</dd></div>
              <div><dt>"Owner"</dt><dd>{c.owner}</dd></div>
            </dl>
            <h3>"Aktivitas Terakhir"</h3>
            <ul class="activity"><li>"Follow-up quote dikirim via WhatsApp"</li><li>"Meeting discovery 30 menit"</li><li>"Case export laporan dibuka"</li></ul>
            <button class="btn dark" on:click=move|_| toast.set("Follow-up demo dijadwalkan besok 09.00".into())>"Jadwalkan Follow-up"</button>
          </aside>
        </div>
      })}
      {move || if toast.get().is_empty() { view!{<span></span>}.into_any() } else {
        view!{<div class="toast" on:click=move|_| toast.set(String::new())>{toast.get()}</div>}.into_any()
      }}
    </div>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
