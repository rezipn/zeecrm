use leptos::prelude::*;
use leptos::wasm_bindgen::{closure::Closure, JsCast};
use leptos::web_sys::HtmlElement;

/// Measure the active nav button's real geometry so the sliding pill sits
/// exactly behind its label (never covering the text).
fn measure_active_nav(nav: &HtmlElement, pill: RwSignal<(i32, i32, bool)>) {
    if let Ok(Some(btn)) = nav.query_selector("button.active") {
        if let Ok(el) = btn.dyn_into::<HtmlElement>() {
            pill.set((el.offset_left(), el.offset_width(), true));
        }
    }
}

// ZeeCRM — Rust + Leptos (CSR) + WebAssembly. Original brand, dummy data only.
// Visual revision follows Rezi's detailed reference prompt, implemented in
// Leptos/CSS (not React) per his earlier instruction to keep Rust.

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

/// Lucide-style stroke icons, hand-drawn SVG paths (no icon library in WASM bundle).
#[component]
fn Icon(name:&'static str) -> impl IntoView {
    let d = match name {
        "layers" => "M12 2 2 7l10 5 10-5-10-5ZM2 17l10 5 10-5M2 12l10 5 10-5",
        "search" => "M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14Zm10 17-4.3-4.3",
        "mail" => "M4 6h16v12H4zM4 7l8 6 8-6",
        "bell" => "M18 16v-5a6 6 0 1 0-12 0v5l-2 3h16l-2-3ZM10 21a2 2 0 0 0 4 0",
        "chev-l" => "M15 5l-7 7 7 7",
        "chev-r" => "M9 5l7 7-7 7",
        "share2" => "M8.6 10.6 15.4 6M8.6 13.4l6.8 4.4M18 3a3 3 0 1 0 0 6 3 3 0 0 0 0-6ZM6 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6ZM18 15a3 3 0 1 0 0 6 3 3 0 0 0 0-6Z",
        "share" => "M12 15V4m0 0L8 8m4-4 4 4M5 13v7h14v-7",
        "star" => "m12 3 2.7 5.6 6.1.8-4.4 4.2 1 6-5.4-2.9-5.4 2.9 1-6L3.2 9.4l6.1-.8L12 3Z",
        "plus" => "M12 5v14M5 12h14",
        "phone" => "M7 2h10a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H7a1 1 0 0 1-1-1V3a1 1 0 0 1 1-1Zm5 17h.01",
        "db" => "M12 3c4.4 0 8 1.1 8 2.5S16.4 8 12 8 4 6.9 4 5.5 7.6 3 12 3Zm-8 2.5v13C4 19.9 7.6 21 12 21s8-1.1 8-2.5v-13M4 12c0 1.4 3.6 2.5 8 2.5s8-1.1 8-2.5",
        "cal" => "M5 5h14a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1Zm-1 5h16M8 3v4M16 3v4",
        "send" => "M21 3 10 14M21 3l-7 18-4-7-7-4 18-7Z",
        "alert" => "M12 3 2 20h20L12 3Zm0 7v5m0 3h.01",
        "moon" => "M20 14.5A8.5 8.5 0 1 1 9.5 4a7 7 0 0 0 10.5 10.5Z",
        "sun" => "M12 17a5 5 0 1 0 0-10 5 5 0 0 0 0 10ZM12 2v2m0 16v2M2 12h2m16 0h2M4.9 4.9l1.4 1.4m11.4 11.4 1.4 1.4m0-14.2-1.4 1.4M6.3 17.7l-1.4 1.4",
        "checkcheck" => "m2 13 4 4L14 9m4 8 4-4M10 17l2 2L20 11",
        "dots" => "M5 12h.01M12 12h.01M19 12h.01",
        "pencil" => "M17 3a2.8 2.8 0 1 1 4 4L8 20l-5 1 1-5L17 3Z",
        "user" => "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8Zm-7 9a7 7 0 0 1 14 0",
        "cursor" => "M5 3l14 7-6.5 1.5L9 18 5 3Z",
        "check" => "m4 12.5 5 5L20 6.5",
        "x" => "M6 6l12 12M18 6 6 18",
        _ => "M12 5v14M5 12h14",
    };
    let cls = if name=="checkcheck" { "icon draw" } else { "icon" };
    view!{ <svg class=cls viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d=d/></svg> }
}

/// Stable dummy portrait per person (randomuser.me stock portraits, never
/// photos from the SugarCRM reference). Unknown/new names get a deterministic
/// pravatar image so every added customer still has a consistent photo.
fn avatar_photo(name:&str)->String{
    let known = match name {
        "Sari Wulandari" => Some("women/44"),
        "Budi Santoso" => Some("men/32"),
        "Rina Amelia" => Some("women/68"),
        "Andi Pratama" => Some("men/75"),
        "Maya Kusuma" => Some("women/17"),
        "Fajar Nugroho" => Some("men/41"),
        "Intan Permata" => Some("women/26"),
        "Rudi Hartono" => Some("men/85"),
        "Rezi Palifta" => Some("men/22"),
        _ => None,
    };
    match known {
        Some(p) => format!("https://randomuser.me/api/portraits/{}.jpg", p),
        None => {
            let n = name.bytes().fold(0usize, |a,b| a + b as usize) % 70 + 1;
            format!("https://i.pravatar.cc/150?img={}", n)
        }
    }
}

/// Dummy-photo avatar with initials fallback if the image fails to load,
/// plus an optional count badge.
#[component]
fn Avatar(name:&'static str, color:&'static str, #[prop(optional)] size:&'static str,
          #[prop(optional)] badge:(&'static str,&'static str)) -> impl IntoView {
    let cls = if size.is_empty() { "avatar".to_string() } else { format!("avatar {}", size) };
    let photo_ok = RwSignal::new(true);
    view!{
      <span class="avatar-wrap" title=name>
        <span class=cls style=format!("background:{}",color)>
          <span class="avatar-initials">{initials(name)}</span>
          {move || if photo_ok.get() {
              view!{<img class="avatar-photo" src=avatar_photo(name) alt=name loading="lazy"
                on:error=move|_| photo_ok.set(false)/>}.into_any()
          } else { view!{<span></span>}.into_any() }}
        </span>
        {if badge.0.is_empty() { view!{<span></span>}.into_any() } else { let (txt,kind)=badge; view!{ <span class=format!("avatar-badge {}",kind)>
            {if txt=="+" { view!{<Icon name="plus"/>}.into_any() } else { view!{<span>{txt}</span>}.into_any() }}
        </span> }.into_any() }}
      </span>
    }
}

#[component]
fn Logo() -> impl IntoView {
    // Rezi's blue #206EE3 logo mark, exact paths he sent.
    view!{ <span class="logo"><span class="logo-mark">
      <svg viewBox="0 0 88 40" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
        <path d="M82.0003 26.0004H72.0003V20.0004C72.0003 18.0228 71.4135 16.0892 70.3148 14.4448C69.2161 12.8005 67.6545 11.5181 65.8275 10.7612C64.0004 10.0045 61.9887 9.80711 60.0492 10.1928C58.1098 10.5788 56.3273 11.531 54.929 12.9292C53.5308 14.3275 52.5786 16.1098 52.1927 18.0493C51.807 19.9889 52.0043 22.0005 52.7611 23.8276C53.5179 25.6546 54.8004 27.2162 56.4447 28.3149C58.0889 29.4135 60.0228 30.0003 62.0003 30.0004H88.0003V40.0005H62.0003C58.045 40.0003 54.1778 38.8268 50.889 36.6294C47.6003 34.4318 45.0365 31.308 43.5228 27.6538C42.3795 24.8935 42.4591 21.5644 40.8206 19.1118C40.0516 17.9608 38.9579 17.0635 37.679 16.5337C36.4003 16.0041 34.9926 15.8653 33.6351 16.1352C32.2775 16.4054 31.0289 17.0715 30.0501 18.0503C29.0714 19.0291 28.4052 20.2776 28.1351 21.6352C27.8652 22.9928 28.0038 24.4003 28.5335 25.6792C29.0633 26.958 29.9607 28.0517 31.1117 28.8208C32.2625 29.5896 33.6162 30.0003 35.0003 30.0004H40.1849C42.0341 34.0344 44.9682 37.4838 48.6673 39.9555C48.6899 39.9706 48.713 39.9854 48.7357 40.0005H35.0003C31.6384 40.0003 28.3514 39.0029 25.556 37.1352C22.7606 35.2673 20.581 32.6124 19.2943 29.5063C18.5015 27.5924 18.4292 25.4273 17.3265 23.7768C16.8871 23.1194 16.2611 22.6068 15.5306 22.3042C14.8 22.0017 13.9956 21.9224 13.2201 22.0766C12.4444 22.231 11.7315 22.6122 11.1722 23.1713C10.6129 23.7306 10.2319 24.4435 10.0775 25.2192C9.9232 25.9948 10.0026 26.7991 10.305 27.5297C10.6077 28.2604 11.1202 28.8862 11.7777 29.3256C12.4353 29.765 13.2094 29.9994 14.0003 29.9995L15.2054 30.0004C15.3285 30.3485 15.4582 30.6953 15.5999 31.0376C17.0866 34.6261 19.5378 37.7267 22.6732 40.0005H14.0003C11.2316 40.0004 8.52413 39.1783 6.22201 37.6401C3.92009 36.1018 2.12528 33.9147 1.06576 31.3569C0.00638986 28.7989 -0.271259 25.9835 0.268881 23.268C0.809149 20.5525 2.14312 18.0579 4.10091 16.1001C6.05872 14.1424 8.55341 12.8082 11.2689 12.268C13.9842 11.728 16.7999 12.0056 19.3577 13.0649C19.8353 13.2627 20.3004 13.4872 20.7503 13.7348C21.393 12.7466 22.1381 11.8217 22.9798 10.9799C25.3571 8.60271 28.3866 6.98262 31.6839 6.32662C34.9813 5.67086 38.4001 6.0079 41.5062 7.29439C42.7854 7.82432 43.9875 8.50735 45.0902 9.32076C45.8774 8.07379 46.8044 6.9113 47.8577 5.85787C50.6546 3.06108 54.2197 1.15697 58.099 0.385214C61.9781 -0.38625 65.9995 0.00946128 69.6536 1.52291C73.3079 3.03664 76.4317 5.60037 78.6292 8.88912C80.8267 12.178 82.0003 16.0449 82.0003 20.0004V26.0004Z" fill="#206EE3"/>
        <path d="M88.0006 3C88.0006 4.65685 86.6575 6 85.0006 6C83.3438 6 82.0006 4.65685 82.0006 3C82.0006 1.34315 83.3438 0 85.0006 0C86.6575 0 88.0006 1.34315 88.0006 3Z" fill="#206EE3"/>
      </svg>
    </span><span class="wordmark"><b>"Zee"</b><span>"CRM"</span></span></span> }
}

#[component]
fn App() -> impl IntoView {
    let page = RwSignal::new("journeys".to_string());
    let dark = RwSignal::new(false);
    let cust = RwSignal::new(customers());
    let opp = RwSignal::new(opps());
    let case_list = RwSignal::new(cases());
    let query = RwSignal::new(String::new());
    let selected = RwSignal::new(None::<usize>);
    let toast = RwSignal::new(String::new());
    let new_name = RwSignal::new(String::new());
    let new_company = RwSignal::new(String::new());
    // Task active flags: col1(2) col2(5) col3(5)
    let tasks = RwSignal::new(vec![true,true, false,false,false,true,true, false,false,true,false,false]);
    let extra = RwSignal::new(0usize);
    let stars = RwSignal::new(vec![false,true,false]);
    let cal_start = RwSignal::new(16i32);
    let cal_end = RwSignal::new(18i32);
    let cal_picking = RwSignal::new(false);
    let mobile = RwSignal::new(0usize); // 0 home, 1 cases, 2 schedule
    let fab_open = RwSignal::new(false);
    // Inbox / notification dropdown panel ("mail" | "bell"), dots clear once opened.
    let panel = RwSignal::new(None::<&'static str>);
    let mail_read = RwSignal::new(false);
    let bell_read = RwSignal::new(false);
    // Sliding nav pill geometry: (left px, width px, measured?)
    let pill = RwSignal::new((0i32, 0i32, false));
    let nav_ref = NodeRef::<leptos::html::Nav>::new();
    // Measure on mount, again after webfont settles, and on window resize.
    Effect::new(move |_| {
        if let Some(nav) = nav_ref.get() {
            measure_active_nav(&nav, pill);
            let nav2 = nav.clone();
            let once = Closure::once_into_js(move || measure_active_nav(&nav2, pill));
            if let Some(win) = leptos::web_sys::window() {
                let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                    once.unchecked_ref(), 800);
                let nav3 = nav.clone();
                let on_resize = Closure::wrap(Box::new(move || {
                    measure_active_nav(&nav3, pill);
                }) as Box<dyn FnMut()>);
                let _ = win.add_event_listener_with_callback(
                    "resize", on_resize.as_ref().unchecked_ref());
                on_resize.forget();
            }
        }
    });

    let go = move |p:&str| { let p=p.to_string(); move |_| page.set(p.clone()) };
    let nav: [(&str,&str);7] = [("journeys","Relationship"),("opportunities","Opportunities"),("leads","Leads"),("calendar","Calendar"),("cases","Cases"),("reports","Reports"),("quotes","Quotes")];
    // Pill geometry is measured from the real buttons (see measure_active_nav).

    let toggle_task = move |i:usize| move |_| tasks.update(|v| v[i]=!v[i]);
    let task_cls = move |i:usize| move || if tasks.get()[i] { "task-label active" } else { "task-label muted" };

    // Avatar group in the panel notch: name, colour, badge text, badge kind.
    let group: [(&str,&str,&str,&str);8] = [
        ("Sari Wulandari","#83A2DB","2","blue"),("Budi Santoso","#CE6969","3","blue"),
        ("Rina Amelia","#E8B86D","2","red"),("Andi Pratama","#7FBF9E","1","red"),
        ("Maya Kusuma","#B49AD9","+","white"),("Fajar Nugroho","#10141A","1","red"),
        ("Intan Permata","#5B74A8","+","white"),("Rudi Hartono","#CE6969","+","white"),
    ];
    let rail: [(&str,&str,&str);9] = [
        ("chev-l","Back","landing"),("share2","Relationship","journeys"),("share","Share","journeys"),
        ("plus","New Lead","leads"),("phone","Mobile","journeys"),
        ("db","Database","leads"),("cal","Calendar","calendar"),("send","Send","quotes"),("alert","Alerts","cases"),
    ];

    view!{
    <div class=move|| if dark.get() {"shell dark"} else {"shell"}>
      {move || if page.get()=="landing" {
        view!{
        <main class="landing">
          <header class="l-nav">
            <Logo/>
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
          <footer class="l-foot"><b>"ZeeCRM"</b><span>"Custom CRM mulai dari kebutuhan timmu · Semarang / remote · Data dummy"</span>
          <button class="btn dark" on:click=go("journeys")>"Coba Demo"</button></footer>
        </main>}.into_any()
      } else {
        view!{
        <div>
        <div class="app">
          <aside class="rail" aria-label="Sidebar">
            {rail.into_iter().enumerate().map(|(i,(icon,label,target))| view!{
              <button class="rail-btn" style=format!("animation-delay:{}ms",i*110) data-label=label aria-label=label on:click=go(target)>
                <Icon name=icon/>
                {if icon=="alert" { view!{<i class="dot-badge"></i>}.into_any() } else { view!{<span></span>}.into_any() }}
              </button>
            }).collect_view()}
            <div class="rail-spacer"></div>
            <button class=move|| if dark.get() {"rail-btn theme active"} else {"rail-btn theme"} data-label="Dark" aria-label="Dark mode"
              on:click=move|_| dark.set(true)><Icon name="moon"/></button>
            <button class=move|| if dark.get() {"rail-btn theme"} else {"rail-btn theme active"} data-label="Light" aria-label="Light mode"
              on:click=move|_| dark.set(false)><Icon name="sun"/></button>
          </aside>

          <main class="main">
            <header class="topbar">
              <button class="logo-btn" aria-label="ZeeCRM home" on:click=go("landing")><Logo/></button>
              <nav class="topnav" aria-label="Main" node_ref=nav_ref>
                <span class="nav-pill" style=move|| { let (l,w,ready)=pill.get();
                  format!("left:{}px;width:{}px;opacity:{}", l, w, if ready {1} else {0}) }></span>
                {nav.into_iter().map(|(p,label)| {
                  let active = move || page.get()==p;
                  view!{ <button class:active=active on:click=move|ev| {
                    if let Some(t) = ev.current_target() {
                      if let Ok(el) = t.dyn_into::<HtmlElement>() {
                        pill.set((el.offset_left(), el.offset_width(), true));
                      }
                    }
                    page.set(p.to_string());
                  }>{label}</button> }
                }).collect_view()}
              </nav>
              <div class="top-actions">
                <button class="circle-btn" aria-label="Search" on:click=go("leads")><Icon name="search"/></button>
                <button class="circle-btn" aria-label="Mail" on:click=move|_| {
                  mail_read.set(true);
                  panel.update(|v| *v = if *v==Some("mail") { None } else { Some("mail") });
                }><Icon name="mail"/>{move|| if mail_read.get() { view!{<span></span>}.into_any() } else { view!{<i class="dot-badge"></i>}.into_any() }}</button>
                <button class="circle-btn" aria-label="Notifications" on:click=move|_| {
                  bell_read.set(true);
                  panel.update(|v| *v = if *v==Some("bell") { None } else { Some("bell") });
                }><Icon name="bell"/>{move|| if bell_read.get() { view!{<span></span>}.into_any() } else { view!{<i class="dot-badge"></i>}.into_any() }}</button>
                <Avatar name="Rezi Palifta" color="#10141A"/>
              </div>
            </header>

            {move || match page.get().as_str() {
              "opportunities" => view!{
                <section class="page">
                  <div class="page-head"><div><h1 class="page-title">"Opportunities"</h1><p>"Pipeline penjualan — geser tahap dengan tombol, nilai total Rp786 jt (dummy)."</p></div>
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
                              <button aria-label="Tahap sebelumnya" disabled=si==0 on:click=move|_| opp.update(|v| if let Some(x)=v.iter_mut().find(|x|x.id==id){x.stage=x.stage.saturating_sub(1)})>"←"</button>
                              <small>{o.owner}</small>
                              <button aria-label="Tahap berikutnya" disabled=si==4 on:click=move|_| { opp.update(|v| if let Some(x)=v.iter_mut().find(|x|x.id==id){x.stage=(x.stage+1).min(4); if x.stage==4{x.prob=100}}); toast.set("Tahap peluang diperbarui (demo)".into()); }>"→"</button>
                            </div>
                          </article> }
                        }).collect_view()}
                      </div>
                    }).collect_view()}
                  </div>
                </section>}.into_any(),
              "leads" => view!{
                <section class="page">
                  <div class="page-head"><div><h1 class="page-title">"Leads & Pelanggan"</h1><p>"Database pelanggan dummy Indonesia. Klik kartu untuk detail."</p></div>
                  <input class="search" placeholder="Cari pelanggan…" prop:value=move||query.get() on:input=move|ev| query.set(event_target_value(&ev))/></div>
                  <div class="split">
                    <div class="cust-grid">
                      {move || { let q=query.get().to_lowercase(); cust.get().into_iter().filter(|c| q.is_empty()||c.name.to_lowercase().contains(&q)||c.company.to_lowercase().contains(&q)).map(|c| {
                        let id=c.id;
                        view!{ <article class="cust-card" on:click=move|_| selected.set(Some(id))>
                          <Avatar name=c.name color=c.color/>
                          <div class="cust-info"><b>{c.name}</b><span>{c.company}</span><small>{format!("{} · {}",c.city,c.segment)}</small></div>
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
                  <div class="page-head"><div><h1 class="page-title">"Calendar Follow-up"</h1><p>"Jadwal follow-up, demo, dan penagihan quote minggu ini."</p></div></div>
                  <div class="cal-grid">
                    {[("Senin","Demo ERP","PT Nusantara Garment","09.00"),("Senin","Follow-up quote","PT Mega Distribusi","13.30"),("Selasa","Training admin","Klinik Sehat Bersama","10.00"),("Rabu","Call discovery","PT Arunika Foods","11.00"),("Kamis","Review SLA cases","PT Sinar Retailindo","09.30"),("Jumat","Closing meeting","CV Berkah Logistik","14.00")].into_iter().map(|(d,t,c,h)| view!{
                      <article class="cal-card"><span>{d}</span><b>{t}</b><p>{c}</p><em>{h}" WIB"</em></article>
                    }).collect_view()}
                  </div>
                  <div class="panel dark-panel"><h3>"Allocate to Resolution Team"</h3><p>"3 follow-up berisiko lewat SLA minggu ini — prioritaskan PT Delta Konstruksi dan PT Mega Distribusi."</p></div>
                </section>}.into_any(),
              "cases" => view!{
                <section class="page">
                  <div class="page-head"><div><h1 class="page-title">"Cases"</h1><p>"Tiket pelanggan dengan prioritas, penugasan, dan SLA."</p></div><span class="pill pink">"2 prioritas tinggi"</span></div>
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
                  <div class="page-head"><div><h1 class="page-title">"Reports"</h1><p>"Ringkasan pipeline, cases, dan aktivitas follow-up (dummy)."</p></div></div>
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
                  <div class="page-head"><div><h1 class="page-title">"Quotes"</h1><p>"Penawaran dari peluang aktif, siap kirim dan follow-up."</p></div></div>
                  <div class="quote-grid">
                    {[("Q-2026-018","PT Nusantara Garment","ERP Produksi & Gudang","Rp185 jt","Terkirim"),("Q-2026-017","CV Berkah Logistik","Dashboard Logistik","Rp75 jt","Negosiasi"),("Q-2026-016","PT Arunika Foods","Website + Katalog B2B","Rp45 jt","Disetujui"),("Q-2026-015","PT Delta Konstruksi","Integrasi Invoice & Pajak","Rp140 jt","Draft")].into_iter().map(|(no,co,t,v,s)| view!{
                      <article class="quote-card"><span>{no}</span><b>{t}</b><p>{co}</p><div><strong>{v}</strong><em>{s}</em></div>
                      <button class="btn ghost" on:click=move|_| toast.set("Quote demo siap dikirim via WhatsApp/email".into())>"Kirim Quote"</button></article>
                    }).collect_view()}
                  </div>
                </section>}.into_any(),
              _ => view!{
                <section class="page journeys-page">
                  <h1 class="page-title journeys-title">"Customer Journeys"</h1>

                  <div class="board panel-main">
                    <div class="board-head">
                      <h2 class="panel-title">"New Case Management"</h2>
                      <div class="notch" aria-label="Team">
                        {group.into_iter().enumerate().map(|(i,(n,col,b,k))| view!{
                          <span class="notch-avatar" style=format!("animation-delay:{}ms",300+i*110)>
                            <Avatar name=n color=col badge=(b,k)/>
                          </span>
                        }).collect_view()}
                      </div>
                      <div class="board-tools">
                        <button class="circle-btn outline" aria-label="Add case" on:click=move|_| toast.set("Case baru dibuat (demo)".into())><Icon name="plus"/></button>
                        <button class="circle-btn outline" aria-label="Share board" on:click=move|_| toast.set("Link board disalin (demo)".into())><Icon name="share"/></button>
                        <button class="circle-btn outline" aria-label="Board calendar" on:click=go("calendar")><Icon name="cal"/></button>
                      </div>
                    </div>

                    <div class="board-cols">
                      <svg class="connectors" viewBox="0 0 1240 470" preserveAspectRatio="none" aria-hidden="true">
                        <defs><marker id="arrow" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0 0L10 5L0 10z" fill="#10141A"/></marker></defs>
                        <path class="conn blue draw-line" d="M288 105 C 305 105, 298 58, 316 58"/>
                        <path class="conn blue draw-line" d="M288 105 C 305 105, 298 140, 316 140"/>
                        <path class="conn blue draw-line" d="M288 320 C 305 320, 298 222, 316 222"/>
                        <path class="conn red flow" d="M592 304 C 608 304, 602 58, 620 58"/>
                        <path class="conn red flow" d="M592 386 C 608 386, 602 140, 620 140"/>
                        <path class="conn red flow" d="M592 386 C 608 386, 602 304, 620 304"/>
                        <path class="conn red flow" d="M592 304 C 608 304, 602 386, 620 386"/>
                        <path class="conn black draw-line" d="M896 222 C 940 222, 905 92, 938 78" marker-end="url(#arrow)"/>
                        {[(288,105),(316,58),(316,140),(288,320),(316,222)].into_iter().map(|(x,y)| view!{<circle class="port blue" cx=x cy=y r="4"/>}).collect_view()}
                        {[(592,304),(620,58),(592,386),(620,140),(620,304),(620,386)].into_iter().map(|(x,y)| view!{<circle class="port red" cx=x cy=y r="4"/>}).collect_view()}
                      </svg>

                      <div class="jcol" style="animation-delay:140ms">
                        <div class="jcard tall">
                          <div class="alloc" on:click=toggle_task(0)>
                            <div class="alloc-top"><Avatar name="Sari Wulandari" color="#83A2DB" size="md"/>
                              <span class="row-tools"><Icon name="checkcheck"/><button class="circle-btn outline sm" aria-label="Schedule allocation"><Icon name="cal"/></button></span></div>
                            <p class=task_cls(0)>"Allocate Case to User!"</p>
                          </div>
                          <div class="hairline"></div>
                          <div class="alloc" on:click=toggle_task(1)>
                            <div class="alloc-top"><Avatar name="Sari Wulandari" color="#83A2DB" size="md"/>
                              <span class="row-tools"><Icon name="checkcheck"/><button class="circle-btn outline sm" aria-label="Schedule acknowledgement"><Icon name="cal"/></button></span></div>
                            <p class=task_cls(1)>"Acknowledge Case receipt to customer!"</p>
                          </div>
                        </div>
                        <p class="col-caption">"Case Allocation"</p>
                      </div>

                      <div class="jcol" style="animation-delay:320ms">
                        <div class="jcard rows">
                          {[("Rina Amelia","#E8B86D","Identify Issue Category",2,true),
                            ("Andi Pratama","#7FBF9E","Identify Issue Severity",3,true),
                            ("Maya Kusuma","#B49AD9","Identify Issue Impact",4,true),
                            ("Intan Permata","#5B74A8","Allocate to Resolution Team",5,false),
                            ("Fajar Nugroho","#10141A","Advise Customer of Resolution estimate",6,false)]
                            .into_iter().enumerate().map(|(r,(n,col,label,idx,checked))| view!{
                            <div class="task-row" style=format!("animation-delay:{}ms",380+r*110) on:click=toggle_task(idx)>
                              <Avatar name=n color=col size="md"/>
                              <p class=task_cls(idx)>{label}</p>
                              {if checked { view!{<span class="row-tools"><Icon name="checkcheck"/><button class="circle-btn outline sm" aria-label="Schedule task"><Icon name="cal"/></button></span>}.into_any() }
                               else { view!{<button class="dots-btn" aria-label="Task options"><Icon name="dots"/></button>}.into_any() }}
                            </div>
                          }).collect_view()}
                        </div>
                        <p class="col-caption">"Issue Identification"</p>
                      </div>

                      <div class="jcol" style="animation-delay:500ms">
                        <div class="jcard rows">
                          <div class="task-row" style="animation-delay:520ms" on:click=toggle_task(7)>
                            <button class="plus-circle" aria-label="Add dependency task" on:click=move|ev| { ev.stop_propagation(); extra.update(|v| *v=(*v+1).min(3)); toast.set("Tugas placeholder ditambahkan".into()); }><Icon name="plus"/></button>
                            <p class=task_cls(7)>"Identify Issue Dependencies"</p>
                          </div>
                          <div class="task-row" style="animation-delay:630ms" on:click=toggle_task(8)>
                            <button class="plus-circle" aria-label="Add resolution task" on:click=move|ev| { ev.stop_propagation(); extra.update(|v| *v=(*v+1).min(3)); toast.set("Tugas placeholder ditambahkan".into()); }><Icon name="plus"/></button>
                            <p class=task_cls(8)>"Identify Issue Resolution"</p>
                          </div>
                          <div class="task-row" style="animation-delay:740ms" on:click=toggle_task(9)>
                            <Avatar name="Rudi Hartono" color="#CE6969" size="md"/>
                            <p class=task_cls(9)>"Estimate Resolution Time"</p>
                            <button class="dots-btn" aria-label="Task options"><Icon name="dots"/></button>
                          </div>
                          <div class="task-row" style="animation-delay:850ms" on:click=toggle_task(10)>
                            <Avatar name="Rina Amelia" color="#E8B86D" size="md"/>
                            <p class=task_cls(10)>"Advise Customer of Resolution Estimate"</p>
                            <button class="dots-btn" aria-label="Task options"><Icon name="dots"/></button>
                          </div>
                          <div class="task-row" style="animation-delay:960ms" on:click=toggle_task(11)>
                            <button class="plus-circle" aria-label="Add resolved task" on:click=move|ev| { ev.stop_propagation(); extra.update(|v| *v=(*v+1).min(3)); toast.set("Tugas placeholder ditambahkan".into()); }><Icon name="plus"/></button>
                            <p class=task_cls(11)>"Advise Customer Issue Resolved"</p>
                          </div>
                          {move || (0..extra.get()).map(|i| view!{
                            <div class="task-row extra-row"><span class="plus-circle ghost"><Icon name="plus"/></span>
                            <p class="task-label muted">{format!("New placeholder task {}", i+1)}</p></div>
                          }).collect_view()}
                        </div>
                        <p class="col-caption">"Technical Resolution"</p>
                      </div>

                      <div class="jcol" style="animation-delay:680ms">
                        <div class="tiles">
                          <div class="tile black" style="--rot:-2deg;animation-delay:0s"><span class="tile-cursor"><Icon name="cursor"/></span>"Request Processing"</div>
                          <div class="tile" style="--rot:2deg;animation-delay:.7s">"Problem Resolution"</div>
                          <div class="tile" style="--rot:1.5deg;animation-delay:1.3s">"Customer Communication"</div>
                          <div class="tile" style="--rot:-1.5deg;animation-delay:.4s">"Testing and Verification"</div>
                          <div class="tile" style="--rot:-2.5deg;animation-delay:1s">"Customer Notification"</div>
                          <div class="tile" style="--rot:2.5deg;animation-delay:1.6s">"Customer Satisfaction"</div>
                        </div>
                        <p class="col-caption">"New Tasks"</p>
                      </div>
                    </div>
                  </div>

                  <div class="bottom-row">
                    <div class="panel panel-blue knowledge">
                      <div class="panel-head"><h2 class="panel-title">"Suggested Knowledge"</h2>
                        <div class="board-tools">
                          <button class="circle-btn outline" aria-label="Add knowledge"><Icon name="plus"/></button>
                          <button class="circle-btn outline" aria-label="Share knowledge"><Icon name="share"/></button>
                          <button class="circle-btn outline" aria-label="Knowledge calendar"><Icon name="cal"/></button>
                        </div></div>
                      <table>
                        <thead><tr><th></th><th>"Subject"</th><th>"Status"</th><th>"Start Date"</th><th>"End Date"</th><th>"Assigned User"</th></tr></thead>
                        <tbody>
                          {[("Design Sprint","Executed","blue","2023-09-30 01:12","2023-10-01 01:11","Sam Frank"),
                            ("Meeting Lead","Scheduled","coral","2023-10-01 07:41","2023-10-01 09:41","Nikki Olav"),
                            ("Onboarding Guide","Executed","blue","2023-10-02 08:00","2023-10-03 10:30","Rezi Palifta")]
                            .into_iter().enumerate().map(|(i,(subj,st,kind,sd,ed,user))| view!{
                            <tr>
                              <td><button class=move|| if stars.get()[i] {"star-btn on"} else {"star-btn"} aria-label="Toggle star"
                                on:click=move|_| stars.update(|v| v[i]=!v[i])><Icon name="star"/></button></td>
                              <td>{subj}</td>
                              <td><em class=format!("status-pill {}",kind)>{st}</em></td>
                              <td class="nowrap">{sd}</td><td class="nowrap">{ed}</td><td>{user}</td>
                            </tr>
                          }).collect_view()}
                        </tbody>
                      </table>
                      <div class="knowledge-foot">
                        <span class="mini-chip blue">"2 Executed"</span>
                        <span class="mini-chip coral">"1 Scheduled"</span>
                        <span class="mini-chip">"3 panduan minggu ini"</span>
                        <p>"Panduan onboarding paling sering dibuka tim support (demo)."</p>
                      </div>
                      <ul class="ticket-activity">
                        <li><i class="dot blue"></i><span><b>"Follow-up quote"</b>" — template WhatsApp + email untuk peluang Negosiasi"</span><time>"12x dibuka"</time></li>
                        <li><i class="dot pink"></i><span><b>"Playbook SLA"</b>" — eskalasi case prioritas tinggi di bawah 2 jam"</span><time>"9x dibuka"</time></li>
                        <li><i class="dot grey"></i><span><b>"Onboarding admin"</b>" — checklist akun, role, dan training cabang"</span><time>"7x dibuka"</time></li>
                      </ul>
                    </div>

                    <div class="panel panel-blue tickets">
                      <div class="panel-head"><h2 class="panel-title">"Support Ticket Journey"</h2>
                        <div class="board-tools">
                          <button class="circle-btn outline" aria-label="Add ticket"><Icon name="plus"/></button>
                          <button class="circle-btn outline" aria-label="Share tickets"><Icon name="share"/></button>
                          <button class="circle-btn outline" aria-label="Ticket calendar"><Icon name="cal"/></button>
                        </div></div>
                      <div class="donuts">
                        <div class="donut-box" title="Executed: 5 tickets">
                          <span class="donut-bubble">"5"</span>
                          <svg viewBox="0 0 200 200" class="donut-svg blue"><circle class="donut-track" cx="100" cy="100" r="78"/><circle class="donut-arc" cx="100" cy="100" r="78"/></svg>
                          <span class="donut-label">"Executed"</span>
                        </div>
                        <div class="donut-box big" title="Active: 7 tickets">
                          <span class="donut-bubble">"7"</span>
                          <svg viewBox="0 0 200 200" class="donut-svg red"><circle class="donut-track" cx="100" cy="100" r="78"/><circle class="donut-arc" cx="100" cy="100" r="78"/></svg>
                          <span class="donut-label">"Active"</span>
                        </div>
                      </div>
                      <div class="ticket-stats">
                        <div><b>"12"</b><span>"Total tiket"</span></div>
                        <div><b>"92%"</b><span>"Tepat SLA"</span></div>
                        <div><b>"1,4 jam"</b><span>"Rata-rata respon"</span></div>
                      </div>
                      <ul class="ticket-activity">
                        <li><i class="dot pink"></i><span><b>"Case #104"</b>" data stok tidak sinkron — sisa SLA 1 jam"</span><time>"Baru saja"</time></li>
                        <li><i class="dot blue"></i><span><b>"Case #101"</b>" export Excel selesai ditangani Rezi"</span><time>"2 jam lalu"</time></li>
                        <li><i class="dot grey"></i><span><b>"Training admin"</b>" Klinik Sehat Bersama terjadwal besok"</span><time>"Besok"</time></li>
                      </ul>
                    </div>
                  </div>
                </section>}.into_any(),
            }}
          </main>
        </div>

        <div class="mobile-app">
          {move || match mobile.get() {
            1 => view!{
            <section class="m-screen">
              <div class="m-top">
                <button class="circle-btn" aria-label="Back" on:click=move|_| mobile.set(0)><Icon name="chev-l"/></button>
                <div class="m-top-right">
                  <button class="circle-btn" aria-label="Add"><Icon name="plus"/></button>
                  <button class="circle-btn" aria-label="Share"><Icon name="share"/></button>
                  <button class="circle-btn" aria-label="Calendar" on:click=move|_| mobile.set(2)><Icon name="cal"/></button>
                </div>
              </div>
              <div class="m-strip" aria-label="Quick actions">
                <button class="circle-btn" aria-label="Search"><Icon name="search"/></button>
                <button class="circle-btn" aria-label="Share nodes"><Icon name="share2"/></button>
                <button class="circle-btn filled-star" aria-label="Starred"><Icon name="star"/></button>
                <button class="circle-btn" aria-label="Mobile"><Icon name="phone"/></button>
                <button class="circle-btn" aria-label="Database"><Icon name="db"/></button>
                <button class="circle-btn" aria-label="Send"><Icon name="send"/></button>
              </div>
              <h1 class="m-title">"New Case"<br/>"Management"</h1>
              <div class="m-case-card">
                <div class="alloc">
                  <div class="alloc-top"><Avatar name="Sari Wulandari" color="#83A2DB" size="md"/>
                    <span class="row-tools"><Icon name="checkcheck"/><button class="circle-btn outline sm" aria-label="Schedule"><Icon name="cal"/></button></span></div>
                  <p class="task-label active">"Allocate Case to User!"</p>
                </div>
                <span class="m-connector-dot"></span>
                <div class="alloc">
                  <div class="alloc-top"><Avatar name="Sari Wulandari" color="#83A2DB" size="md"/>
                    <span class="row-tools"><Icon name="checkcheck"/><button class="circle-btn outline sm" aria-label="Schedule"><Icon name="cal"/></button></span></div>
                  <p class="task-label active">"Acknowledge Case receipt to customer!"</p>
                </div>
              </div>
              <div class="m-chips">
                <div class="m-chip"><Avatar name="Rina Amelia" color="#E8B86D" size="sm"/><span>"Identify Issue Category"</span><Icon name="checkcheck"/><button class="circle-btn outline sm" aria-label="Schedule"><Icon name="cal"/></button></div>
                <div class="m-chip"><Avatar name="Maya Kusuma" color="#B49AD9" size="sm"/><span>"Identify Issue Impact"</span><Icon name="checkcheck"/><button class="circle-btn outline sm" aria-label="Schedule"><Icon name="cal"/></button></div>
              </div>
              <div class="m-pills">
                <button class="m-pill dark" on:click=move|_| mobile.set(2)>
                  <Avatar name="Intan Permata" color="#5B74A8" size="sm"/><span>"Allocate to Resolution Team"</span><Icon name="dots"/>
                </button>
                <div class="m-pill light"><Avatar name="Fajar Nugroho" color="#10141A" size="sm"/><span>"Advise Customer…"</span></div>
              </div>
              <nav class="m-dock" aria-label="Dock">
                <button class="circle-btn" aria-label="Add"><Icon name="plus"/></button>
                <button class="circle-btn" aria-label="Share"><Icon name="share"/></button>
                <button class="circle-btn black" aria-label="Scheduled assignments" on:click=move|_| mobile.set(2)><Icon name="cal"/></button>
              </nav>
            </section>}.into_any(),
            2 => view!{
            <section class="m-screen">
              <div class="m-top">
                <button class="circle-btn" aria-label="Back" on:click=move|_| mobile.set(1)><Icon name="chev-l"/></button>
                <div class="m-top-right">
                  <button class="circle-btn" aria-label="Add"><Icon name="plus"/></button>
                  <button class="circle-btn" aria-label="Share"><Icon name="share"/></button>
                  <button class="circle-btn" aria-label="Calendar"><Icon name="cal"/></button>
                </div>
              </div>
              <div class="m-sched-head">
                <h1 class="m-title">"Scheduled"<br/>"Assignments"</h1>
                <Avatar name="Intan Permata" color="#5B74A8" size="lg"/>
              </div>
              <div class="m-assign-row"><span class="grip">"⠿"</span><b>"Design Sprint"</b>
                <em class="status-pill blue">"Executed"</em>
                <button class="circle-btn outline sm" aria-label="Schedule"><Icon name="cal"/></button>
                <Avatar name="Rina Amelia" color="#E8B86D" size="sm"/></div>

              <div class="m-cal-card">
                <div class="m-cal-head"><h2>"Allocate to"<br/>"Resolution Team!"</h2>
                  <Avatar name="Fajar Nugroho" color="#CE6969" size="md"/></div>
                <p class="m-month">"October"</p>
                <div class="m-cal-grid">
                  {["Mo","Tu","We","Th","Fr","Sa","Su"].into_iter().map(|d| view!{<span class="m-dow">{d}</span>}).collect_view()}
                  {(0..6).map(|_| view!{<span class="m-day empty"></span>}).collect_view()}
                  {(1..=31i32).map(|d| {
                    let cls = move || {
                      let (s,e) = (cal_start.get(), cal_end.get());
                      if d>=s && d<=e { if s==e {"m-day range single"} else if d==s {"m-day range start"} else if d==e {"m-day range end"} else {"m-day range mid"} }
                      else if matches!(d,3|4|10|11|12|13|23|24) { "m-day grey" } else { "m-day" }
                    };
                    view!{ <button class=cls aria-label=format!("October {}",d) on:click=move|_| {
                      if !cal_picking.get() { cal_start.set(d); cal_end.set(d); cal_picking.set(true); }
                      else if d>=cal_start.get() { cal_end.set(d); cal_picking.set(false); }
                      else { cal_start.set(d); cal_end.set(d); }
                    }>{d}</button> }
                  }).collect_view()}
                </div>
                <div class="m-cal-foot">
                  <div><span>"Start Date"</span><b>{move|| format!("2023-10-{:02}",cal_start.get())}</b></div>
                  <div><span>"End Date"</span><b>{move|| format!("2023-10-{:02}",cal_end.get())}</b></div>
                  <button class="m-check" aria-label="Confirm dates" on:click=move|_| toast.set("Jadwal assignment disimpan (demo)".into())><Icon name="check"/></button>
                </div>
              </div>

              <div class="m-assign-row"><span class="grip">"⠿"</span><b>"Meeting Lead"</b>
                <em class="status-pill coral">"Scheduled"</em>
                <button class="circle-btn outline sm" aria-label="Schedule"><Icon name="cal"/></button>
                <Avatar name="Andi Pratama" color="#7FBF9E" size="sm"/></div>
            </section>}.into_any(),
            _ => view!{
            <section class="m-screen">
              <div class="m-home-head">
                <Logo/>
                <div class="m-top-right">
                  <button class="circle-btn" aria-label="Mail" on:click=move|_| {
                    mail_read.set(true);
                    panel.update(|v| *v = if *v==Some("mail") { None } else { Some("mail") });
                  }><Icon name="mail"/>{move|| if mail_read.get() { view!{<span></span>}.into_any() } else { view!{<i class="dot-badge"></i>}.into_any() }}</button>
                  <button class="circle-btn" aria-label="Notifications" on:click=move|_| {
                    bell_read.set(true);
                    panel.update(|v| *v = if *v==Some("bell") { None } else { Some("bell") });
                  }><Icon name="bell"/>{move|| if bell_read.get() { view!{<span></span>}.into_any() } else { view!{<i class="dot-badge"></i>}.into_any() }}</button>
                  <Avatar name="Rezi Palifta" color="#10141A" size="md"/>
                </div>
              </div>
              <h1 class="m-title">"Customer"<br/>"Journeys"</h1>

              <article class="m-project" on:click=move|_| mobile.set(1)>
                <div class="m-project-head"><h2>"Brand Identity"</h2>
                  <span class="row-tools"><button class="circle-btn outline sm" aria-label="Edit"><Icon name="pencil"/></button>
                  <button class="circle-btn outline sm" aria-label="Calendar"><Icon name="cal"/></button></span></div>
                <div class="m-avatars">
                  {[("Fajar Nugroho","#CE6969","1","red"),("Budi Santoso","#8a8f98","3","grey"),
                    ("Sari Wulandari","#83A2DB","8","blue"),("Andi Pratama","#8a8f98","2","grey"),
                    ("Rina Amelia","#E8B86D","4","orange")]
                    .into_iter().map(|(n,c,b,k)| view!{<Avatar name=n color=c size="md" badge=(b,k)/>}).collect_view()}
                </div>
                <p class="m-alloc-label">"Task allocation"</p>
                <div class="m-segments"><i class="seg blue"></i><i class="seg yellow"></i><i class="seg orange"></i><i class="seg red"></i></div>
                <div class="m-stats">
                  <div><b class="count">"134"<small>" hrs."</small></b><span>"Lead time"</span></div>
                  <div><b class="count">"12,310"<small>" $"</small></b><span>"Development budget"</span></div>
                  <div><b class="count"><Icon name="user"/>" 5"</b><span>"Team members"</span></div>
                  <div><b class="count">"2"</b><span>"Iterations"</span></div>
                </div>
                <button class="m-next" aria-label="Open cases" on:click=move|ev| { ev.stop_propagation(); mobile.set(1); }><Icon name="chev-r"/></button>
              </article>

              <article class="m-project behind" on:click=move|_| mobile.set(1)>
                <h2>"Product Design"</h2>
                <div class="m-avatars">
                  {[("Sari Wulandari","#83A2DB"),("Rina Amelia","#E8B86D"),("Maya Kusuma","#B49AD9"),("Fajar Nugroho","#10141A")]
                    .into_iter().map(|(n,c)| view!{<Avatar name=n color=c size="sm"/>}).collect_view()}
                </div>
                <p class="m-alloc-label">"Task allocation"</p>
                <div class="m-behind-foot"><span class="m-segments small"><i class="seg blue"></i><i class="seg yellow"></i><i class="seg red"></i></span>
                <b>"42,110 $"</b></div>
              </article>

              {move || if fab_open.get() { view!{
                <div class="m-fab-menu">
                  <button on:click=move|_| { fab_open.set(false); mobile.set(1); }>"New Case"</button>
                  <button on:click=move|_| { fab_open.set(false); mobile.set(2); }>"Assignment"</button>
                </div>}.into_any() } else { view!{<span></span>}.into_any() }}
              <button class=move|| if fab_open.get() {"m-fab open"} else {"m-fab"} aria-label="Create"
                on:click=move|_| fab_open.update(|v| *v=!*v)><Icon name="plus"/></button>
            </section>}.into_any(),
          }}
        </div>
        </div>}.into_any()
      }}

      {move || selected.get().and_then(|id| cust.get().into_iter().find(|c|c.id==id)).map(|c| view!{
        <div class="drawer-backdrop" on:click=move|_| selected.set(None)>
          <aside class="drawer" on:click=move|ev| ev.stop_propagation()>
            <button class="close" aria-label="Close" on:click=move|_| selected.set(None)><Icon name="x"/></button>
            <Avatar name=c.name color=c.color size="lg"/>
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
      {move || panel.get().map(|kind| {
        let is_mail = kind=="mail";
        let items: [(&str,&str,&str,&str,&str);3] = if is_mail { [
          ("Sari Wulandari","#83A2DB","Re: Quote ERP Produksi","Terima kasih, kami review minggu ini ya.","09.12"),
          ("Budi Santoso","#CE6969","Jadwal demo dashboard","Besok jam 10 bisa? Tim gudang ikut.","Kemarin"),
          ("Rina Amelia","#E8B86D","Minta tambah user HR","Tolong buatkan 2 akun admin cabang.","Kemarin"),
        ] } else { [
          ("Fajar Nugroho","#10141A","Case #104 mendekati SLA","Data stok tidak sinkron — sisa 1 jam.","Baru saja"),
          ("Intan Permata","#5B74A8","Follow-up quote Q-2026-017","Belum ada balasan 3 hari.","2 jam lalu"),
          ("Rudi Hartono","#CE6969","Peluang naik ke Negosiasi","Dashboard Logistik peluang 80%.","Kemarin"),
        ] };
        view!{
        <div class="panel-backdrop" on:click=move|_| panel.set(None)>
          <aside class="inbox-panel" role="dialog" aria-label=if is_mail {"Pesan"} else {"Notifikasi"}
            on:click=move|ev| ev.stop_propagation()>
            <header>
              <div><h3>{if is_mail {"Pesan"} else {"Notifikasi"}}</h3>
              <p>{if is_mail {"3 pesan pelanggan (demo)"} else {"3 notifikasi terbaru (demo)"}}</p></div>
              <button class="circle-btn outline sm" aria-label="Tutup panel" on:click=move|_| panel.set(None)><Icon name="x"/></button>
            </header>
            <ul class="inbox-list">
              {items.into_iter().enumerate().map(|(i,(n,col,title,desc,time))| view!{
                <li style=format!("animation-delay:{}ms", i*110)>
                  <Avatar name=n color=col size="md"/>
                  <div class="inbox-body"><b>{title}</b><span>{n}" — "{desc}</span></div>
                  <time>{time}</time>
                </li>
              }).collect_view()}
            </ul>
            <footer>
              <button class="btn dark" on:click=move|_| { panel.set(None); page.set(if is_mail {"leads".into()} else {"cases".into()}); }>
                {if is_mail {"Lihat Pelanggan"} else {"Lihat Cases"}}
              </button>
            </footer>
          </aside>
        </div>}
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
