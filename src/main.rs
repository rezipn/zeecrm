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

/// Slow ease-out number count-up (Reports KPI, hero, mobile stats).
/// Jumps straight to the final value under prefers-reduced-motion or fast mode.
#[component]
fn CountUp(target: i32, #[prop(optional)] delay_ms: i32, #[prop(optional)] comma: bool) -> impl IntoView {
    let val = RwSignal::new(0i32);
    Effect::new(move |_| {
        let Some(win) = leptos::web_sys::window() else { val.set(target); return };
        let reduced = win.match_media("(prefers-reduced-motion: reduce)")
            .ok().flatten().map(|m| m.matches()).unwrap_or(false);
        let fast = win.document()
            .and_then(|d| d.query_selector(".shell.fast").ok().flatten()).is_some();
        if reduced || fast { val.set(target); return; }
        let frame = std::rc::Rc::new(std::cell::Cell::new(0i32));
        let handle = std::rc::Rc::new(std::cell::Cell::new(0i32));
        let (frame2, handle2) = (frame.clone(), handle.clone());
        let tick = Closure::wrap(Box::new(move || {
            let f = frame2.get() + 1;
            frame2.set(f);
            let t = (f as f64 / 105.0).min(1.0); // ~1.7s at 16ms ticks
            let eased = 1.0 - (1.0 - t).powi(3);
            val.set((target as f64 * eased).round() as i32);
            if t >= 1.0 {
                if let Some(w) = leptos::web_sys::window() {
                    w.clear_interval_with_handle(handle2.get());
                }
            }
        }) as Box<dyn FnMut()>);
        let start = Closure::once_into_js(move || {
            if let Some(w) = leptos::web_sys::window() {
                if let Ok(id) = w.set_interval_with_callback_and_timeout_and_arguments_0(
                    tick.as_ref().unchecked_ref(), 16) {
                    handle.set(id);
                }
            }
            tick.forget();
        });
        let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
            start.unchecked_ref(), delay_ms.max(0));
    });
    view!{ <span class="count-num">{move || {
        let v = val.get();
        if comma && v >= 1000 { format!("{},{}", v / 1000, format!("{:03}", v % 1000)) }
        else { v.to_string() }
    }}</span> }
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
#[derive(Clone, Debug)]
struct Quote { id: usize, no: &'static str, company: &'static str, title: &'static str, amount: &'static str, status: &'static str }
#[derive(Clone, Debug)]
struct Event { id: usize, day: &'static str, title: &'static str, company: &'static str, time: &'static str }
#[derive(Clone, Debug)]
struct Know { id: usize, subject: &'static str, status: &'static str, start: &'static str, end: &'static str, user: &'static str }
fn quotes() -> Vec<Quote> { vec![
 Quote{id:1,no:"Q-2026-018",company:"PT Nusantara Garment",title:"ERP Produksi & Gudang",amount:"Rp185 jt",status:"Terkirim"},
 Quote{id:2,no:"Q-2026-017",company:"CV Berkah Logistik",title:"Dashboard Logistik",amount:"Rp75 jt",status:"Negosiasi"},
 Quote{id:3,no:"Q-2026-016",company:"PT Arunika Foods",title:"Website + Katalog B2B",amount:"Rp45 jt",status:"Disetujui"},
 Quote{id:4,no:"Q-2026-015",company:"PT Delta Konstruksi",title:"Integrasi Invoice & Pajak",amount:"Rp140 jt",status:"Draft"},
]}
fn events() -> Vec<Event> { vec![
 Event{id:1,day:"Senin",title:"Demo ERP",company:"PT Nusantara Garment",time:"09.00"},
 Event{id:2,day:"Senin",title:"Follow-up quote",company:"PT Mega Distribusi",time:"13.30"},
 Event{id:3,day:"Selasa",title:"Training admin",company:"Klinik Sehat Bersama",time:"10.00"},
 Event{id:4,day:"Rabu",title:"Call discovery",company:"PT Arunika Foods",time:"11.00"},
 Event{id:5,day:"Kamis",title:"Review SLA cases",company:"PT Sinar Retailindo",time:"09.30"},
 Event{id:6,day:"Jumat",title:"Closing meeting",company:"CV Berkah Logistik",time:"14.00"},
]}
fn knows() -> Vec<Know> { vec![
 Know{id:1,subject:"Design Sprint",status:"Executed",start:"2023-09-30 01:12",end:"2023-10-01 01:11",user:"Sam Frank"},
 Know{id:2,subject:"Meeting Lead",status:"Scheduled",start:"2023-10-01 07:41",end:"2023-10-01 09:41",user:"Nikki Olav"},
 Know{id:3,subject:"Onboarding Guide",status:"Executed",start:"2023-10-02 08:00",end:"2023-10-03 10:30",user:"Rezi Palifta"},
]}
const TASK_LABELS: [&str;12] = ["Allocate Case to User!","Acknowledge Case receipt to customer!","Identify Issue Category","Identify Issue Severity","Identify Issue Impact","Allocate to Resolution Team","Advise Customer of Resolution estimate","Identify Issue Dependencies","Identify Issue Resolution","Estimate Resolution Time","Advise Customer of Resolution Estimate","Advise Customer Issue Resolved"];
const TILE_LABELS: [&str;6] = ["Request Processing","Problem Resolution","Customer Communication","Testing and Verification","Customer Notification","Customer Satisfaction"];
fn leak(s:String)->&'static str{ Box::leak(s.into_boxed_str()) }
fn inbox_items(is_mail:bool)->[(&'static str,&'static str,&'static str,&'static str,&'static str);3]{
 if is_mail { [
  ("Sari Wulandari","#83A2DB","Re: Quote ERP Produksi","Terima kasih, kami review minggu ini ya. Modul gudang dan produksi per jam sudah sesuai kebutuhan kami, tinggal finalisasi jadwal training.","09.12"),
  ("Budi Santoso","#CE6969","Jadwal demo dashboard","Besok jam 10 bisa? Tim gudang ikut sekalian supaya bisa tanya soal stok dan surat jalan.","Kemarin"),
  ("Rina Amelia","#E8B86D","Minta tambah user HR","Tolong buatkan 2 akun admin cabang untuk HR dan supervisor toko.","Kemarin"),
 ] } else { [
  ("Fajar Nugroho","#10141A","Case #104 mendekati SLA","Data stok tidak sinkron — sisa SLA 1 jam, prioritas tinggi.","Baru saja"),
  ("Intan Permata","#5B74A8","Follow-up quote Q-2026-017","Belum ada balasan 3 hari dari CV Berkah Logistik.","2 jam lalu"),
  ("Rudi Hartono","#CE6969","Peluang naik ke Negosiasi","Dashboard Logistik peluang closing 80%.","Kemarin"),
 ] }
}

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
    // Rezi's Z logo mark, recoloured to the ZeeCRM theme: blue #83A2DB + coral #CE6969.
    view!{ <span class="logo"><span class="logo-mark">
      <svg viewBox="0 0 50 39" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
        <path d="M16.4992 2H37.5808L22.0816 24.9729H1L16.4992 2Z" fill="#83A2DB"/>
        <path d="M17.4231 27.1022L11.4199 36.0002H33.5015L49.0007 13.0273H32.7031L23.2071 27.1022H17.4231Z" fill="#CE6969"/>
      </svg>
    </span><span class="wordmark"><b>"Zee"</b><span>"CRM"</span></span></span> }
}

#[component]
fn App() -> impl IntoView {
    let page = RwSignal::new("landing".to_string());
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
    let extra = RwSignal::new(Vec::<String>::new());
    let stars = RwSignal::new(vec![false,true,false]);
    let cal_start = RwSignal::new(16i32);
    let cal_end = RwSignal::new(18i32);
    let cal_picking = RwSignal::new(false);
    let mobile = RwSignal::new(0usize); // 0 home, 1 cases, 2 schedule
    let fab_open = RwSignal::new(false);
    // Inbox / notification dropdown panel ("mail" | "bell"), dots clear once opened.
    let panel = RwSignal::new(None::<&'static str>);
    let quote_list = RwSignal::new(quotes());
    let event_list = RwSignal::new(events());
    let know_list = RwSignal::new(knows());
    let archived = RwSignal::new(Vec::<String>::new());
    let modal = RwSignal::new(None::<(String,usize)>);
    let confirm_del = RwSignal::new(None::<(String,usize,String)>);
    let search_open = RwSignal::new(false);
    let profile_open = RwSignal::new(false);
    let search_q = RwSignal::new(String::new());
    let f1 = RwSignal::new(String::new());
    let f2 = RwSignal::new(String::new());
    let f3 = RwSignal::new(String::new());
    let f4 = RwSignal::new(String::new());
    let reply = RwSignal::new(String::new());
    let copied = RwSignal::new(false);
    let fast_anim = RwSignal::new(false);
    let demo_email = RwSignal::new(String::new());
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
    let open = move |k:&'static str, id:usize| modal.set(Some((k.to_string(), id)));
    let open_form = move |k:&'static str, id:usize| {
        let (a,b,c,d):(String,String,String,String) = match k {
            "edit-cust" => cust.get().into_iter().find(|x|x.id==id).map(|x|(x.name.into(),x.company.into(),x.city.into(),x.status.into())).unwrap_or_default(),
            "edit-opp" => opp.get().into_iter().find(|x|x.id==id).map(|x|(x.title.into(),x.company.into(),x.amount.to_string(),x.owner.into())).unwrap_or_default(),
            "edit-case" => case_list.get().into_iter().find(|x|x.id==id).map(|x|(x.title.into(),x.company.into(),x.priority.into(),x.assignee.into())).unwrap_or_default(),
            "edit-quote" => quote_list.get().into_iter().find(|x|x.id==id).map(|x|(x.title.into(),x.company.into(),x.amount.into(),x.status.into())).unwrap_or_default(),
            "edit-event" => event_list.get().into_iter().find(|x|x.id==id).map(|x|(x.title.into(),x.company.into(),x.day.into(),x.time.into())).unwrap_or_default(),
            "edit-know" => know_list.get().into_iter().find(|x|x.id==id).map(|x|(x.subject.into(),x.user.into(),x.status.into(),x.start.into())).unwrap_or_default(),
            "schedule" => ("Follow-up pelanggan".into(), "".into(), "Besok".into(), "09.00".into()),
            "add-case" => ("".into(), "".into(), "Sedang".into(), "Rezi".into()),
            "add-quote" => ("".into(), "".into(), "Rp50 jt".into(), "Draft".into()),
            "add-event" => ("".into(), "".into(), "Senin".into(), "09.00".into()),
            "add-know" => ("".into(), "Rezi Palifta".into(), "Scheduled".into(), "2026-12-19 09:00".into()),
            "add-cust" => ("".into(), "".into(), "Semarang".into(), "Baru".into()),
            "add-opp" => ("".into(), "".into(), "50".into(), "Rezi".into()),
            "add-task" => ("".into(), "Rezi".into(), "".into(), "".into()),
            _ => Default::default(),
        };
        f1.set(a); f2.set(b); f3.set(c); f4.set(d);
        modal.set(Some((k.to_string(), id)));
    };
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
    let rail: [(&str,&str,&str);8] = [
        ("chev-l","Back","landing"),("share2","Relationship","journeys"),
        ("plus","New Lead","leads"),("phone","Mobile","journeys"),
        ("db","Database","leads"),("cal","Calendar","calendar"),("send","Send","quotes"),("alert","Alerts","cases"),
    ];

    view!{
    <div class=move|| match (dark.get(), fast_anim.get()) { (true,true)=>"shell dark fast", (true,false)=>"shell dark", (false,true)=>"shell fast", _=>"shell" }>
      {move || if page.get()=="landing" {
        view!{
        <main class="landing lz">
          <section class="lz-hero">
            <header class="lz-nav">
              <span class="lz-logo-pill"><Logo/></span>
              <nav>
                <button on:click=go("journeys")>"Relationship"</button>
                <button on:click=go("opportunities")>"Opportunities"</button>
                <button on:click=go("leads")>"Leads"</button>
                <button on:click=go("cases")>"Cases"</button>
                <button on:click=go("reports")>"Reports"</button>
              </nav>
              <button class="lz-btn white" on:click=go("journeys")>"Coba Demo"</button>
            </header>
            <div class="lz-hero-grid">
              <div class="lz-hero-copy">
                <span class="lz-eyebrow">"DEMO PORTFOLIO · DATA DUMMY · RUST + WEBASSEMBLY"</span>
                <h1>"Pelanggan terurus, peluang tidak hilang di tengah jalan."</h1>
                <p>"ZeeCRM menyatukan leads, pipeline peluang, cases, kalender follow-up, quotes, dan laporan dalam satu alur Customer Journeys yang jelas — dari case masuk sampai pelanggan puas."</p>
                <div class="lz-email">
                  <input type="email" placeholder="Email kerja kamu (opsional, demo)" aria-label="Email demo"
                    prop:value=move||demo_email.get() on:input=move|ev| demo_email.set(event_target_value(&ev))/>
                  <button on:click=go("journeys")>"Masuk Demo →"</button>
                </div>
                <small>"Tanpa daftar, tanpa kirim email. Semua data di demo ini dummy."</small>
                <div class="lz-hero-links">
                  <button on:click=go("opportunities")>"Lihat Pipeline"</button>
                  <button on:click=go("reports")>"Lihat Laporan"</button>
                </div>
              </div>
              <div class="lz-hero-visual" aria-hidden="true">
                <div class="lz-float lz-float-stat">
                  <span>"Follow-up tepat waktu"</span>
                  <b><CountUp target=92 delay_ms=700/>"%"</b>
                  <div class="lz-mini-bars"><i style="height:38%"></i><i style="height:55%"></i><i style="height:47%"></i><i style="height:72%"></i><i style="height:92%"></i></div>
                </div>
                <div class="lz-float lz-float-photo">
                  <img src="sari.svg" alt="Foto dummy pelanggan"
                    on:error=move|ev| { if let Some(t)=ev.current_target() { if let Ok(el)=t.dyn_into::<HtmlElement>() { let _=el.set_attribute("style","display:none"); } } }/>
                  <div><b>"Sari Wulandari"</b><span>"PT Nusantara Garment · dummy"</span></div>
                </div>
                <div class="lz-float lz-float-case">
                  <span class="lz-check"><Icon name="check"/></span>
                  <div><b>"Case selesai"</b><span>"SLA terjaga · demo"</span></div>
                </div>
                <div class="lz-float lz-float-pipe">
                  <span>"Pipeline peluang"</span><b>"Rp"<CountUp target=786 delay_ms=900/>" jt"</b>
                  <div class="lz-pipe-track"><i></i></div>
                </div>
              </div>
            </div>
          </section>

          <section class="lz-strip reveal">
            <button on:click=go("leads")><b><CountUp target=8 delay_ms=200/></b><span>"Pelanggan dummy siap dijelajahi"</span></button>
            <button on:click=go("opportunities")><b>"Rp"<CountUp target=786 delay_ms=350/>" jt"</b><span>"Nilai pipeline peluang demo"</span></button>
            <button on:click=go("cases")><b><CountUp target=6 delay_ms=500/></b><span>"Cases aktif dengan SLA"</span></button>
            <button on:click=go("reports")><b><CountUp target=7 delay_ms=650/></b><span>"Menu terhubung, tanpa tombol mati"</span></button>
          </section>

          <section class="lz-section reveal">
            <div class="lz-sec-head">
              <span class="lz-label">"LAYANAN"</span>
              <div><h2>"Satu sistem untuk seluruh perjalanan pelanggan"</h2>
              <p>"Setiap modul di bawah ini bisa langsung kamu klik dan coba di dashboard demo."</p></div>
            </div>
            <div class="lz-services">
              <div class="lz-service-main">
                <h3>"Solusi yang disediakan"</h3>
                <button on:click=go("journeys")>"Customer Journeys"</button>
                <button on:click=go("leads")>"Leads & Pelanggan"</button>
                <button class="active" on:click=go("opportunities")>"Pipeline Peluang"</button>
                <button on:click=go("cases")>"Cases & SLA"</button>
                <button on:click=go("quotes")>"Quotes & Penawaran"</button>
              </div>
              <button class="lz-card" on:click=go("journeys")><span class="lz-ic"><Icon name="share2"/></span><b>"Customer Journeys"</b><p>"Alur case dari alokasi, identifikasi isu, resolusi teknis, sampai tugas baru — beralur dan terlihat."</p><span class="lz-more">"Buka alur →"</span></button>
              <button class="lz-card" on:click=go("calendar")><span class="lz-ic"><Icon name="cal"/></span><b>"Kalender Follow-up"</b><p>"Jadwal demo, training, dan penagihan quote tidak lagi tercecer di catatan pribadi."</p><span class="lz-more">"Lihat jadwal →"</span></button>
              <button class="lz-card" on:click=go("reports")><span class="lz-ic"><Icon name="db"/></span><b>"Laporan Pipeline"</b><p>"KPI, pipeline per tahap, dan cases per prioritas, lengkap dengan export CSV."</p><span class="lz-more">"Lihat laporan →"</span></button>
              <button class="lz-card" on:click=go("quotes")><span class="lz-ic"><Icon name="send"/></span><b>"Quotes Cepat"</b><p>"Penawaran dari peluang aktif, status terkirim sampai disetujui terpantau jelas."</p><span class="lz-more">"Lihat quotes →"</span></button>
            </div>
          </section>

          <section class="lz-why reveal">
            <span class="lz-label light">"KENAPA ZEECRM"</span>
            <h2>"Dibangun dari pengalaman operasi nyata, bukan sekadar tampilan."</h2>
            <div class="lz-why-grid">
              <div><b>"Alur, bukan daftar"</b><p>"Customer Journeys menunjukkan siapa mengerjakan apa dan tahap berikutnya, seperti alur kerja tim sungguhan."</p></div>
              <div><b>"Semua tombol hidup"</b><p>"Search, pesan, notifikasi, CRUD, sampai export CSV — tidak ada tombol pajangan di demo ini."</p></div>
              <div><b>"Rust WebAssembly"</b><p>"Frontend Rust Leptos yang dikompilasi ke WebAssembly: ringan, cepat, dan beda dari CRM kebanyakan."</p></div>
            </div>
            <button class="lz-btn white" on:click=go("journeys")>"Coba Dashboard-nya"</button>
          </section>

          <section class="lz-section reveal">
            <div class="lz-sec-head">
              <span class="lz-label">"TESTIMONI DUMMY"</span>
              <div><h2>"Kata mereka di data demo ini"</h2>
              <p>"Nama dan kutipan berikut dummy untuk keperluan portofolio, bukan testimoni pelanggan asli."</p></div>
            </div>
            <div class="lz-testi">
              <article><Avatar name="Sari Wulandari" color="#83A2DB"/><p>"Alur case-nya jelas, tim kami tahu persis tahap berikutnya tanpa tanya-tanya lagi."</p><b>"Sari Wulandari"</b><span>"PT Nusantara Garment · dummy"</span></article>
              <article><Avatar name="Budi Santoso" color="#CE6969"/><p>"Pipeline dan follow-up quote akhirnya satu tempat. Tidak ada lagi peluang yang lupa dikejar."</p><b>"Budi Santoso"</b><span>"CV Berkah Logistik · dummy"</span></article>
              <article><Avatar name="Rina Amelia" color="#E8B86D"/><p>"Kalender follow-up dan SLA case membantu cabang kami tetap rapi setiap minggu."</p><b>"Rina Amelia"</b><span>"PT Sinar Retailindo · dummy"</span></article>
            </div>
          </section>

          <section class="lz-cta reveal">
            <div><h2>"Siap lihat CRM-nya bekerja?"</h2>
            <p>"Masuk ke dashboard demo, klik semua menunya, dan bayangkan alur ini untuk timmu."</p></div>
            <button class="lz-btn white big" on:click=go("journeys")>"Masuk Dashboard Demo →"</button>
          </section>

          <footer class="lz-footer reveal">
            <div class="lz-footer-grid">
              <div class="lz-footer-brand"><Logo/></div>
              <nav class="lz-footer-col" aria-label="Navigation">
                <h4>"NAVIGATION"</h4>
                <button on:click=go("landing")>"Home"</button>
                <button on:click=go("journeys")>"Dashboard Demo"</button>
                <button on:click=go("leads")>"Leads & Pelanggan"</button>
                <button on:click=go("reports")>"Reports"</button>
                <a href="https://rezipn.github.io/porto-rezi/" target="_blank" rel="noopener noreferrer">"Portfolio Rezi ↗"</a>
              </nav>
              <nav class="lz-footer-col" aria-label="Privacy">
                <h4>"PRIVACY"</h4>
                <button on:click=move|_| open("help",0)>"Privacy Policy"</button>
                <button on:click=move|_| open("help",0)>"Terms & Conditions"</button>
                <button on:click=move|_| open("help",0)>"Refund Policy"</button>
                <button on:click=move|_| open("help",0)>"Bantuan Demo"</button>
              </nav>
              <nav class="lz-footer-col" aria-label="Products">
                <h4>"PRODUCTS"</h4>
                <button on:click=go("journeys")>"Customer Journeys"</button>
                <button on:click=go("opportunities")>"Pipeline Peluang"</button>
                <button on:click=go("cases")>"Cases & SLA"</button>
                <button on:click=go("quotes")>"Quotes"</button>
                <button on:click=go("calendar")>"Kalender Follow-up"</button>
              </nav>
              <nav class="lz-footer-col" aria-label="Social">
                <h4>"SOCIAL"</h4>
                <a href="https://rezipn.github.io/porto-rezi/" target="_blank" rel="noopener noreferrer">"Portfolio ↗"</a>
                <a href="https://github.com/rezipn" target="_blank" rel="noopener noreferrer">"GitHub ↗"</a>
                <a href="https://www.linkedin.com/in/reziipn" target="_blank" rel="noopener noreferrer">"LinkedIn ↗"</a>
                <a href="https://dribbble.com/reziipn" target="_blank" rel="noopener noreferrer">"Dribbble ↗"</a>
              </nav>
            </div>
            <div class="lz-footer-mid">
              <span class="lz-footer-sq" aria-hidden="true"></span>
              <p>"ZeeCRM menyatukan leads, pipeline, cases, dan follow-up dalam satu alur Customer Journeys — demo portofolio Rezi Palifta Nadaredo, data dummy, dibangun dengan Rust WebAssembly. Semarang / remote."</p>
              <div class="lz-footer-icons">
                <a href="https://rezipn.github.io/porto-rezi/" target="_blank" rel="noopener noreferrer" aria-label="Portfolio Rezi"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7"><circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c2.7 2.6 4 5.7 4 9s-1.3 6.4-4 9c-2.7-2.6-4-5.7-4-9s1.3-6.4 4-9Z"/></svg></a>
                <a href="https://github.com/rezipn" target="_blank" rel="noopener noreferrer" aria-label="GitHub rezipn"><svg viewBox="0 0 24 24" fill="currentColor"><path d="M12 2a10 10 0 0 0-3.2 19.5c.5.1.7-.2.7-.5v-1.7c-2.8.6-3.4-1.2-3.4-1.2-.5-1.2-1.1-1.5-1.1-1.5-.9-.6.1-.6.1-.6 1 .1 1.5 1 1.5 1 .9 1.6 2.4 1.1 3 .9.1-.7.4-1.1.6-1.4-2.2-.2-4.6-1.1-4.6-4.9 0-1.1.4-2 1-2.7-.1-.2-.4-1.2.1-2.6 0 0 .8-.3 2.7 1a9.4 9.4 0 0 1 5 0c1.9-1.3 2.7-1 2.7-1 .5 1.4.2 2.4.1 2.6.6.7 1 1.6 1 2.7 0 3.8-2.4 4.7-4.6 4.9.4.3.7.9.7 1.9V21c0 .3.2.6.7.5A10 10 0 0 0 12 2Z"/></svg></a>
                <a href="https://www.linkedin.com/in/reziipn" target="_blank" rel="noopener noreferrer" aria-label="LinkedIn reziipn"><svg viewBox="0 0 24 24" fill="currentColor"><path d="M4.98 3.5a2.5 2.5 0 1 1 0 5 2.5 2.5 0 0 1 0-5ZM3 9h4v12H3zM9 9h3.8v1.7h.1c.5-1 1.8-2 3.8-2 4 0 4.8 2.7 4.8 6.1V21h-4v-5.5c0-1.3 0-3-1.9-3s-2.1 1.4-2.1 2.9V21H9z"/></svg></a>
                <a href="https://dribbble.com/reziipn" target="_blank" rel="noopener noreferrer" aria-label="Dribbble reziipn"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7"><circle cx="12" cy="12" r="9"/><path d="M5.5 6.5c4 4.5 8.5 6.8 14 6.8M19.5 8.5c-4.8 1-9.7 4.6-12.6 10M9 3.6c3.4 3.2 5.8 7.4 7 12.6"/></svg></a>
              </div>
            </div>
            <p class="lz-footer-credit">"© 2026 ZeeCRM · Demo portfolio, data dummy · Foto latar: Pawel Czerwinski / Unsplash · Foto dummy: Unsplash"</p>
            <svg class="lz-footer-giant" viewBox="0 0 1000 88" preserveAspectRatio="none" aria-hidden="true"><defs><linearGradient id="lz-chrome-face" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="0" y2="122"><stop offset="0" stop-color="#FFFFFF"/><stop offset=".10" stop-color="#F2F5FF"/><stop offset=".22" stop-color="#C9D4F6"/><stop offset=".33" stop-color="#8296E4"/><stop offset=".41" stop-color="#26266B"/><stop offset=".49" stop-color="#7C4DDB"/><stop offset=".56" stop-color="#E9A8F2"/><stop offset=".62" stop-color="#FFFFFF"/><stop offset=".70" stop-color="#DCE6FF"/><stop offset=".82" stop-color="#8FA3D9"/><stop offset=".92" stop-color="#3A3E7E"/><stop offset="1" stop-color="#12122E"/></linearGradient><linearGradient id="lz-chrome-iri" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#7C3AED" stop-opacity=".55"/><stop offset=".22" stop-color="#7C3AED" stop-opacity="0"/><stop offset=".45" stop-color="#2563EB" stop-opacity=".5"/><stop offset=".66" stop-color="#2563EB" stop-opacity="0"/><stop offset=".85" stop-color="#EC4899" stop-opacity=".5"/><stop offset="1" stop-color="#EC4899" stop-opacity=".15"/></linearGradient><linearGradient id="lz-chrome-ext" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#1B1B4D"/><stop offset=".3" stop-color="#3B2A7A"/><stop offset=".55" stop-color="#1E3A8A"/><stop offset=".8" stop-color="#6D28A8"/><stop offset="1" stop-color="#171738"/></linearGradient><linearGradient id="lz-chrome-ext-b" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#34347A"/><stop offset=".3" stop-color="#5B3FA8"/><stop offset=".55" stop-color="#2E4FA3"/><stop offset=".8" stop-color="#9333C4"/><stop offset="1" stop-color="#2A2A5E"/></linearGradient><linearGradient id="lz-chrome-sheen" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="620" y2="122"><stop offset="0" stop-color="#FFFFFF" stop-opacity=".95"/><stop offset=".28" stop-color="#FFFFFF" stop-opacity=".18"/><stop offset=".5" stop-color="#FFFFFF" stop-opacity="0"/><stop offset=".78" stop-color="#FFFFFF" stop-opacity=".55"/><stop offset="1" stop-color="#FFFFFF" stop-opacity="0"/></linearGradient><filter id="lz-giant-soft" x="-5%" y="-30%" width="110%" height="200%"><feGaussianBlur stdDeviation="6"/></filter><filter id="lz-spark-glow" x="-120%" y="-120%" width="340%" height="340%"><feGaussianBlur stdDeviation="3.2" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter></defs><text x="16" y="172" textLength="977" lengthAdjust="spacingAndGlyphs" fill="#23235C" opacity=".45" filter="url(#lz-giant-soft)">"ZEECRM"</text><text x="21.0" y="183.0" textLength="977" lengthAdjust="spacingAndGlyphs" fill="url(#lz-chrome-ext)" stroke="rgba(16,16,48,.7)" stroke-width="2.6" stroke-linejoin="round" paint-order="stroke">"ZEECRM"</text><text x="19.95" y="181.25" textLength="977" lengthAdjust="spacingAndGlyphs" fill="url(#lz-chrome-ext-b)" stroke="rgba(16,16,48,.7)" stroke-width="2.6" stroke-linejoin="round" paint-order="stroke">"ZEECRM"</text><text x="18.9" y="179.5" textLength="977" lengthAdjust="spacingAndGlyphs" fill="url(#lz-chrome-ext)" stroke="rgba(16,16,48,.7)" stroke-width="2.6" stroke-linejoin="round" paint-order="stroke">"ZEECRM"</text><text x="17.85" y="177.75" textLength="977" lengthAdjust="spacingAndGlyphs" fill="url(#lz-chrome-ext-b)" stroke="rgba(16,16,48,.7)" stroke-width="2.6" stroke-linejoin="round" paint-order="stroke">"ZEECRM"</text><text x="16.8" y="176.0" textLength="977" lengthAdjust="spacingAndGlyphs" fill="url(#lz-chrome-ext)" stroke="rgba(16,16,48,.7)" stroke-width="2.6" stroke-linejoin="round" paint-order="stroke">"ZEECRM"</text><text x="15.75" y="174.25" textLength="977" lengthAdjust="spacingAndGlyphs" fill="url(#lz-chrome-ext-b)" stroke="rgba(16,16,48,.7)" stroke-width="2.6" stroke-linejoin="round" paint-order="stroke">"ZEECRM"</text><text x="14.7" y="172.5" textLength="977" lengthAdjust="spacingAndGlyphs" fill="url(#lz-chrome-ext)" stroke="rgba(16,16,48,.7)" stroke-width="2.6" stroke-linejoin="round" paint-order="stroke">"ZEECRM"</text><text x="13.65" y="170.75" textLength="977" lengthAdjust="spacingAndGlyphs" fill="url(#lz-chrome-ext-b)" stroke="rgba(16,16,48,.7)" stroke-width="2.6" stroke-linejoin="round" paint-order="stroke">"ZEECRM"</text><text x="12.6" y="169.0" textLength="977" lengthAdjust="spacingAndGlyphs" fill="url(#lz-chrome-ext)" stroke="rgba(16,16,48,.7)" stroke-width="2.6" stroke-linejoin="round" paint-order="stroke">"ZEECRM"</text><text x="11.55" y="167.25" textLength="977" lengthAdjust="spacingAndGlyphs" fill="url(#lz-chrome-ext-b)" stroke="rgba(16,16,48,.7)" stroke-width="2.6" stroke-linejoin="round" paint-order="stroke">"ZEECRM"</text><text x="10.5" y="165.5" textLength="977" lengthAdjust="spacingAndGlyphs" fill="url(#lz-chrome-ext)" stroke="rgba(16,16,48,.7)" stroke-width="2.6" stroke-linejoin="round" paint-order="stroke">"ZEECRM"</text><text x="9.45" y="163.75" textLength="977" lengthAdjust="spacingAndGlyphs" fill="url(#lz-chrome-ext-b)" stroke="rgba(16,16,48,.7)" stroke-width="2.6" stroke-linejoin="round" paint-order="stroke">"ZEECRM"</text><text x="8.4" y="162.0" textLength="977" lengthAdjust="spacingAndGlyphs" fill="url(#lz-chrome-ext)" stroke="rgba(16,16,48,.7)" stroke-width="2.6" stroke-linejoin="round" paint-order="stroke">"ZEECRM"</text><text x="7.35" y="160.25" textLength="977" lengthAdjust="spacingAndGlyphs" fill="url(#lz-chrome-ext-b)" stroke="rgba(16,16,48,.7)" stroke-width="2.6" stroke-linejoin="round" paint-order="stroke">"ZEECRM"</text><text x="6.3" y="158.5" textLength="977" lengthAdjust="spacingAndGlyphs" fill="url(#lz-chrome-ext)" stroke="rgba(16,16,48,.7)" stroke-width="2.6" stroke-linejoin="round" paint-order="stroke">"ZEECRM"</text><text x="5.25" y="156.75" textLength="977" lengthAdjust="spacingAndGlyphs" fill="url(#lz-chrome-ext-b)" stroke="rgba(16,16,48,.7)" stroke-width="2.6" stroke-linejoin="round" paint-order="stroke">"ZEECRM"</text><text x="4.2" y="155.0" textLength="977" lengthAdjust="spacingAndGlyphs" fill="url(#lz-chrome-ext)" stroke="rgba(16,16,48,.7)" stroke-width="2.6" stroke-linejoin="round" paint-order="stroke">"ZEECRM"</text><text x="3.15" y="153.25" textLength="977" lengthAdjust="spacingAndGlyphs" fill="url(#lz-chrome-ext-b)" stroke="rgba(16,16,48,.7)" stroke-width="2.6" stroke-linejoin="round" paint-order="stroke">"ZEECRM"</text><text x="2.1" y="151.5" textLength="977" lengthAdjust="spacingAndGlyphs" fill="url(#lz-chrome-ext)" stroke="rgba(16,16,48,.7)" stroke-width="2.6" stroke-linejoin="round" paint-order="stroke">"ZEECRM"</text><text x="1.05" y="149.75" textLength="977" lengthAdjust="spacingAndGlyphs" fill="url(#lz-chrome-ext-b)" stroke="rgba(16,16,48,.7)" stroke-width="2.6" stroke-linejoin="round" paint-order="stroke">"ZEECRM"</text><text x="0" y="148" textLength="977" lengthAdjust="spacingAndGlyphs" fill="none" stroke="rgba(18,18,54,.9)" stroke-width="11" stroke-linejoin="round">"ZEECRM"</text><text x="0" y="148" textLength="977" lengthAdjust="spacingAndGlyphs" fill="url(#lz-chrome-face)" stroke="rgba(255,255,255,.95)" stroke-width="2.2" stroke-linejoin="round" paint-order="stroke">"ZEECRM"</text><text x="0" y="148" textLength="977" lengthAdjust="spacingAndGlyphs" fill="url(#lz-chrome-iri)">"ZEECRM"</text><text x="0" y="148" textLength="977" lengthAdjust="spacingAndGlyphs" fill="url(#lz-chrome-sheen)">"ZEECRM"</text><text x="0" y="144.4" textLength="977" lengthAdjust="spacingAndGlyphs" fill="none" stroke="rgba(255,255,255,.98)" stroke-width="3" stroke-linejoin="round">"ZEECRM"</text><text x="0" y="151.8" textLength="977" lengthAdjust="spacingAndGlyphs" fill="none" stroke="rgba(30,27,90,.55)" stroke-width="2.4" stroke-linejoin="round">"ZEECRM"</text><path d="M0,-15 L2.6999999999999997,-2.6999999999999997 L15,0 L2.6999999999999997,2.6999999999999997 L0,15 L-2.6999999999999997,2.6999999999999997 L-15,0 L-2.6999999999999997,-2.6999999999999997 Z" transform="translate(118 16)" fill="#FFFFFF" opacity="1" filter="url(#lz-spark-glow)"/><path d="M0,-11 L1.98,-1.98 L11,0 L1.98,1.98 L0,11 L-1.98,1.98 L-11,0 L-1.98,-1.98 Z" transform="translate(408 9)" fill="#FFFFFF" opacity="0.95" filter="url(#lz-spark-glow)"/><path d="M0,-13 L2.34,-2.34 L13,0 L2.34,2.34 L0,13 L-2.34,2.34 L-13,0 L-2.34,-2.34 Z" transform="translate(655 24)" fill="#FFFFFF" opacity="1" filter="url(#lz-spark-glow)"/><path d="M0,-16 L2.88,-2.88 L16,0 L2.88,2.88 L0,16 L-2.88,2.88 L-16,0 L-2.88,-2.88 Z" transform="translate(905 13)" fill="#FFFFFF" opacity="1" filter="url(#lz-spark-glow)"/><path d="M0,-8 L1.44,-1.44 L8,0 L1.44,1.44 L0,8 L-1.44,1.44 L-8,0 L-1.44,-1.44 Z" transform="translate(262 44)" fill="#FFFFFF" opacity="0.8" filter="url(#lz-spark-glow)"/><path d="M0,-9 L1.6199999999999999,-1.6199999999999999 L9,0 L1.6199999999999999,1.6199999999999999 L0,9 L-1.6199999999999999,1.6199999999999999 L-9,0 L-1.6199999999999999,-1.6199999999999999 Z" transform="translate(790 52)" fill="#FFFFFF" opacity="0.85" filter="url(#lz-spark-glow)"/></svg>
          </footer>
        </main>}.into_any()
      } else {
        view!{
        <div>
        <div class="app">
          <aside class="rail" aria-label="Sidebar">
            {rail.into_iter().enumerate().map(|(i,(icon,label,target))| view!{
              <button class="rail-btn" style=format!("animation-delay:{}ms",i*110) data-label=label aria-label=label on:click=move|_| match icon {
                "plus" => { page.set("leads".into()); open_form("add-cust",0); }
                "phone" => open("mobile",0),
                _ => page.set(target.to_string()),
              }>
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
                <button class="circle-btn" aria-label="Search" on:click=move|_| search_open.set(true)><Icon name="search"/></button>
                <button class="circle-btn" aria-label="Mail" on:click=move|_| {
                  mail_read.set(true);
                  panel.update(|v| *v = if *v==Some("mail") { None } else { Some("mail") });
                }><Icon name="mail"/>{move|| if mail_read.get() { view!{<span></span>}.into_any() } else { view!{<i class="dot-badge"></i>}.into_any() }}</button>
                <button class="circle-btn" aria-label="Notifications" on:click=move|_| {
                  bell_read.set(true);
                  panel.update(|v| *v = if *v==Some("bell") { None } else { Some("bell") });
                }><Icon name="bell"/>{move|| if bell_read.get() { view!{<span></span>}.into_any() } else { view!{<i class="dot-badge"></i>}.into_any() }}</button>
                <button class="avatar-btn" aria-label="Profil dan pengaturan" on:click=move|_| profile_open.update(|v| *v=!*v)>
                  <Avatar name="Rezi Palifta" color="#10141A"/></button>
              </div>
            </header>

            {move || match page.get().as_str() {
              "opportunities" => view!{
                <section class="page">
                  <div class="page-head"><div><h1 class="page-title">"Opportunities"</h1><p>"Pipeline penjualan — geser tahap dengan tombol, nilai total Rp786 jt (dummy)."</p></div>
                  <button class="btn dark" on:click=move|_| open_form("add-opp",0)>"+ Tambah Peluang"</button></div>
                  <div class="pipeline">
                    {STAGES.into_iter().enumerate().map(|(si,stage)| view!{
                      <div class="pipe-col">
                        <header><b>{stage}</b><span>{move || opp.get().iter().filter(|o|o.stage==si).count()}</span></header>
                        {move || opp.get().into_iter().filter(|o|o.stage==si).map(|o| {
                          let id=o.id;
                          view!{ <article class="opp-card clickable" on:click=move|_| open("opp",id)>
                            <b>{o.title}</b><span>{o.company}</span>
                            <div class="opp-meta"><strong>{money(o.amount)}</strong><em>{format!("{}%",o.prob)}</em></div>
                            <div class="meter"><i style=format!("width:{}%",o.prob)></i></div>
                            <div class="opp-actions">
                              <button aria-label="Tahap sebelumnya" disabled=si==0 on:click=move|ev| { ev.stop_propagation(); opp.update(|v| if let Some(x)=v.iter_mut().find(|x|x.id==id){x.stage=x.stage.saturating_sub(1)}); }>"←"</button>
                              <small>{o.owner}</small>
                              <button aria-label="Tahap berikutnya" disabled=si==4 on:click=move|ev| { ev.stop_propagation(); opp.update(|v| if let Some(x)=v.iter_mut().find(|x|x.id==id){x.stage=(x.stage+1).min(4); if x.stage==4{x.prob=100}}); toast.set("Tahap peluang diperbarui (demo)".into()); }>"→"</button>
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
                  <div class="page-head"><div><h1 class="page-title">"Calendar Follow-up"</h1><p>"Jadwal follow-up, demo, dan penagihan quote minggu ini. Klik kartu untuk detail."</p></div>
                  <button class="btn dark" on:click=move|_| open_form("add-event",0)>"+ Tambah Jadwal"</button></div>
                  <div class="cal-grid">
                    {move || event_list.get().into_iter().map(|e| { let eid=e.id; view!{
                      <article class="cal-card clickable" on:click=move|_| open("event",eid)>
                        <div class="card-top"><span class="day-chip">{e.day}</span><em class="card-time">{e.time}" WIB"</em></div>
                        <b class="card-title">{e.title}</b><p class="card-sub">{e.company}</p>
                      </article>
                    }}).collect_view()}
                  </div>
                  <div class="panel dark-panel"><h3>"Allocate to Resolution Team"</h3><p>"3 follow-up berisiko lewat SLA minggu ini — prioritaskan PT Delta Konstruksi dan PT Mega Distribusi."</p>
                  <button class="btn light" on:click=go("cases")>"Lihat Cases Berisiko"</button></div>
                </section>}.into_any(),
              "cases" => view!{
                <section class="page">
                  <div class="page-head"><div><h1 class="page-title">"Cases"</h1><p>"Tiket pelanggan dengan prioritas, penugasan, dan SLA."</p></div><div class="head-actions"><span class="pill pink">"2 prioritas tinggi"</span><button class="btn dark" on:click=move|_| open_form("add-case",0)>"+ Tambah Case"</button></div></div>
                  <div class="case-list">
                    {move || case_list.get().into_iter().map(|c| { let id=c.id; view!{
                      <article class="case-card clickable" on:click=move|_| open("case",id)>
                        <span class="case-id">{format!("#{}",c.id)}</span>
                        <div><b>{c.title}</b><span>{c.company}</span></div>
                        <em class=format!("prio {}",c.priority)>{c.priority}</em>
                        <span class="assignee">{c.assignee}</span><span class="sla">"SLA "{c.sla}</span>
                        <button class="btn ghost" aria-label="Majukan status case" on:click=move|ev| { ev.stop_propagation(); case_list.update(|v| if let Some(x)=v.iter_mut().find(|x|x.id==id){
                        x.status = match x.status { "Baru"=>"Proses","Proses"=>"Menunggu","Menunggu"=>"Terjadwal","Terjadwal"=>"Selesai",_=>"Baru" }; });
                        toast.set("Status case diperbarui".into()); }>{move || case_list.get().iter().find(|x|x.id==id).map(|x|x.status).unwrap_or("")}</button>
                      </article> }}).collect_view()}
                  </div>
                </section>}.into_any(),
              "reports" => view!{
                <section class="page">
                  <div class="page-head"><div><h1 class="page-title">"Reports"</h1><p>"Ringkasan pipeline, cases, dan aktivitas follow-up (dummy). Klik kartu untuk membuka menunya."</p></div>
                  <div class="head-actions">
                    <a class="btn ghost" href="data:text/csv;charset=utf-8,Metrik,Nilai%0APipeline,Rp786%20jt%0AWon,Rp45%20jt%0ACases%20aktif,5%0AFollow-up,92%25%0A" download="zeecrm-report.csv">"Export CSV"</a>
                    <button class="btn dark" on:click=move|_| open("report",0)>"Detail Laporan"</button>
                  </div></div>
                  <div class="kpis">
                    <button on:click=go("opportunities")><span>"Pipeline"</span><b>"Rp"<CountUp target=786 delay_ms=350/>" jt"</b><small>"+18% bulan ini"</small></button>
                    <button on:click=go("opportunities")><span>"Won"</span><b>"Rp"<CountUp target=45 delay_ms=500/>" jt"</b><small>"1 peluang"</small></button>
                    <button on:click=go("cases")><span>"Cases aktif"</span><b><CountUp target=5 delay_ms=650/></b><small>"2 prioritas tinggi"</small></button>
                    <button on:click=go("calendar")><span>"Follow-up"</span><b><CountUp target=92 delay_ms=800/>"%"</b><small>"tepat waktu"</small></button>
                  </div>
                  <div class="split">
                    <div class="panel"><h3>"Pipeline per Tahap"</h3>
                      {STAGES.into_iter().enumerate().map(|(i,s)| { let w=[18,32,55,78,100][i]; view!{
                        <button class="bar-row" on:click=go("opportunities")><span>{s}</span><div class="bar"><i style=format!("width:{}%",w)></i></div><b><CountUp target=w delay_ms=(750+i as i32*190)/>"%"</b></button> }}).collect_view()}
                    </div>
                    <div class="panel"><h3>"Cases per Prioritas"</h3>
                      <div class="donut-wrap"><button class="donut" aria-label="Lihat cases" on:click=go("cases")></button><ul><li class="clickable" on:click=move|_| open("know",1)><i class="dot blue"></i>"Sedang 2"</li><li><i class="dot pink"></i>"Tinggi 2"</li><li><i class="dot grey"></i>"Rendah 2"</li></ul></div>
                    </div>
                  </div>
                </section>}.into_any(),
              "quotes" => view!{
                <section class="page">
                  <div class="page-head"><div><h1 class="page-title">"Quotes"</h1><p>"Penawaran dari peluang aktif, siap kirim dan follow-up. Klik kartu untuk detail."</p></div>
                  <button class="btn dark" on:click=move|_| open_form("add-quote",0)>"+ Tambah Quote"</button></div>
                  <div class="quote-grid">
                    {move || quote_list.get().into_iter().map(|q| { let qid=q.id; view!{
                      <article class="quote-card clickable" on:click=move|_| open("quote",qid)>
                        <div class="card-top"><span class="day-chip">{q.no}</span><em class="quote-status">{q.status}</em></div>
                        <b class="card-title">{q.title}</b><p class="card-sub">{q.company}</p>
                        <div class="quote-amount"><strong>{q.amount}</strong></div>
                      <button class="btn ghost" on:click=move|ev| { ev.stop_propagation();
                        quote_list.update(|v| if let Some(x)=v.iter_mut().find(|x|x.id==qid){x.status="Terkirim";});
                        toast.set("Quote ditandai terkirim ke pelanggan (demo)".into()); }>"Kirim Quote"</button></article>
                    }}).collect_view()}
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
                          <button class="notch-avatar" style=format!("animation-delay:{}ms",300+i*110) aria-label=n
                            on:click=move|_| selected.set(Some(i+1))>
                            <Avatar name=n color=col badge=(b,k)/>
                          </button>
                        }).collect_view()}
                      </div>
                      <div class="board-tools">
                        <button class="circle-btn outline" aria-label="Add case" on:click=move|_| open_form("add-case",0)><Icon name="plus"/></button>
                        <button class="circle-btn outline" aria-label="Share board" on:click=move|_| { copied.set(false); open("share",0); }><Icon name="share"/></button>
                        <button class="circle-btn outline" aria-label="Board calendar" on:click=go("calendar")><Icon name="cal"/></button>
                      </div>
                    </div>

                    <div class="board-cols">
                      <svg class="connectors" viewBox="0 0 1240 470" preserveAspectRatio="none" aria-hidden="true">
                        <defs><marker id="arrow" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0 0L10 5L0 10z" fill="currentColor"/></marker></defs>
                        <path class="conn blue draw-line" d="M292 121 C 306 121, 300 45, 315 45"/>
                        <path class="conn blue draw-line" d="M292 121 C 306 121, 300 136, 315 136"/>
                        <path class="conn blue draw-line" d="M292 362 C 306 362, 300 227, 315 227"/>
                        <path class="conn red flow" d="M606 318 C 620 318, 616 45, 631 45"/>
                        <path class="conn red flow" d="M606 409 C 620 409, 616 136, 631 136"/>
                        <path class="conn red flow" d="M606 409 C 620 409, 616 318, 631 318"/>
                        <path class="conn red flow" d="M606 318 C 620 318, 616 409, 631 409"/>
                        <path class="conn black draw-line" d="M922 227 C 952 227, 918 84, 946 66" marker-end="url(#arrow)"/>
                        {[(292,121),(315,45),(315,136),(292,362),(315,227)].into_iter().map(|(x,y)| view!{<circle class="port blue" cx=x cy=y r="4"/>}).collect_view()}
                        {[(606,318),(631,45),(606,409),(631,136),(631,318),(631,409)].into_iter().map(|(x,y)| view!{<circle class="port red" cx=x cy=y r="4"/>}).collect_view()}
                      </svg>

                      <div class="jcol" style="animation-delay:140ms">
                        <div class="jcard tall">
                          <div class="alloc" on:click=toggle_task(0)>
                            <div class="alloc-top"><Avatar name="Sari Wulandari" color="#83A2DB" size="md"/>
                              <span class="row-tools"><Icon name="checkcheck"/><button class="circle-btn outline sm" aria-label="Schedule allocation" on:click=move|ev| { ev.stop_propagation(); open_form("schedule",0); }><Icon name="cal"/></button></span></div>
                            <p class=task_cls(0)>"Allocate Case to User!"</p>
                          </div>
                          <div class="hairline"></div>
                          <div class="alloc" on:click=toggle_task(1)>
                            <div class="alloc-top"><Avatar name="Sari Wulandari" color="#83A2DB" size="md"/>
                              <span class="row-tools"><Icon name="checkcheck"/><button class="circle-btn outline sm" aria-label="Schedule acknowledgement" on:click=move|ev| { ev.stop_propagation(); open_form("schedule",0); }><Icon name="cal"/></button></span></div>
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
                              {if checked { view!{<span class="row-tools"><Icon name="checkcheck"/><button class="circle-btn outline sm" aria-label="Schedule task"
                                 on:click=move|ev| { ev.stop_propagation(); open_form("schedule",0); }><Icon name="cal"/></button></span>}.into_any() }
                               else { view!{<button class="dots-btn" aria-label="Task options"
                                 on:click=move|ev| { ev.stop_propagation(); open("task",idx); }><Icon name="dots"/></button>}.into_any() }}
                            </div>
                          }).collect_view()}
                        </div>
                        <p class="col-caption">"Issue Identification"</p>
                      </div>

                      <div class="jcol" style="animation-delay:500ms">
                        <div class="jcard rows">
                          <div class="task-row" style="animation-delay:520ms" on:click=toggle_task(7)>
                            <button class="plus-circle" aria-label="Add dependency task" on:click=move|ev| { ev.stop_propagation(); extra.update(|v| if v.len()<3 { v.push(format!("New placeholder task {}", v.len()+1)); }); toast.set("Tugas baru ditambahkan ke Technical Resolution".into()); }><Icon name="plus"/></button>
                            <p class=task_cls(7)>"Identify Issue Dependencies"</p>
                          </div>
                          <div class="task-row" style="animation-delay:630ms" on:click=toggle_task(8)>
                            <button class="plus-circle" aria-label="Add resolution task" on:click=move|ev| { ev.stop_propagation(); extra.update(|v| if v.len()<3 { v.push(format!("New placeholder task {}", v.len()+1)); }); toast.set("Tugas baru ditambahkan ke Technical Resolution".into()); }><Icon name="plus"/></button>
                            <p class=task_cls(8)>"Identify Issue Resolution"</p>
                          </div>
                          <div class="task-row" style="animation-delay:740ms" on:click=toggle_task(9)>
                            <Avatar name="Rudi Hartono" color="#CE6969" size="md"/>
                            <p class=task_cls(9)>"Estimate Resolution Time"</p>
                            <button class="dots-btn" aria-label="Task options" on:click=move|ev| { ev.stop_propagation(); open("task",9); }><Icon name="dots"/></button>
                          </div>
                          <div class="task-row" style="animation-delay:850ms" on:click=toggle_task(10)>
                            <Avatar name="Rina Amelia" color="#E8B86D" size="md"/>
                            <p class=task_cls(10)>"Advise Customer of Resolution Estimate"</p>
                            <button class="dots-btn" aria-label="Task options" on:click=move|ev| { ev.stop_propagation(); open("task",10); }><Icon name="dots"/></button>
                          </div>
                          <div class="task-row" style="animation-delay:960ms" on:click=toggle_task(11)>
                            <button class="plus-circle" aria-label="Add resolved task" on:click=move|ev| { ev.stop_propagation(); extra.update(|v| if v.len()<3 { v.push(format!("New placeholder task {}", v.len()+1)); }); toast.set("Tugas baru ditambahkan ke Technical Resolution".into()); }><Icon name="plus"/></button>
                            <p class=task_cls(11)>"Advise Customer Issue Resolved"</p>
                          </div>
                          {move || extra.get().into_iter().enumerate().map(|(i,label)| view!{
                            <div class="task-row extra-row" on:click=move|_| open("task", 100+i)><span class="plus-circle ghost"><Icon name="plus"/></span>
                            <p class="task-label muted">{label}</p>
                            <button class="dots-btn" aria-label="Hapus tugas" on:click=move|ev| { ev.stop_propagation(); extra.update(|v| { if i<v.len() { v.remove(i); } }); toast.set("Tugas dihapus".into()); }><Icon name="x"/></button></div>
                          }).collect_view()}
                        </div>
                        <p class="col-caption">"Technical Resolution"</p>
                      </div>

                      <div class="jcol" style="animation-delay:680ms">
                        <div class="tiles">
                          <button class="tile black" on:click=move|_| open("tile",0) style="--rot:-2deg;animation-delay:0s"><span class="tile-cursor"><Icon name="cursor"/></span>"Request Processing"</button>
                          <button class="tile" on:click=move|_| open("tile",1) style="--rot:2deg;animation-delay:.7s">"Problem Resolution"</button>
                          <button class="tile" on:click=move|_| open("tile",2) style="--rot:1.5deg;animation-delay:1.3s">"Customer Communication"</button>
                          <button class="tile" on:click=move|_| open("tile",3) style="--rot:-1.5deg;animation-delay:.4s">"Testing and Verification"</button>
                          <button class="tile" on:click=move|_| open("tile",4) style="--rot:-2.5deg;animation-delay:1s">"Customer Notification"</button>
                          <button class="tile" on:click=move|_| open("tile",5) style="--rot:2.5deg;animation-delay:1.6s">"Customer Satisfaction"</button>
                        </div>
                        <p class="col-caption">"New Tasks"</p>
                      </div>
                    </div>
                  </div>

                  <div class="bottom-row">
                    <div class="panel panel-blue knowledge">
                      <div class="panel-head"><h2 class="panel-title">"Suggested Knowledge"</h2>
                        <div class="board-tools">
                          <button class="circle-btn outline" aria-label="Add knowledge" on:click=move|_| open_form("add-know",0)><Icon name="plus"/></button>
                          <button class="circle-btn outline" aria-label="Share knowledge" on:click=move|_| { copied.set(false); open("share",0); }><Icon name="share"/></button>
                          <button class="circle-btn outline" aria-label="Knowledge calendar" on:click=go("calendar")><Icon name="cal"/></button>
                        </div></div>
                      <div class="table-wrap"><table>
                        <thead><tr><th></th><th>"Subject"</th><th>"Status"</th><th>"Start Date"</th><th>"End Date"</th><th>"Assigned User"</th></tr></thead>
                        <tbody>
                          {move || know_list.get().into_iter().enumerate().map(|(i,k)| { let kid=k.id;
                            let kind = if k.status=="Executed" {"blue"} else {"coral"}; view!{
                            <tr class="clickable" on:click=move|_| open("know",kid)>
                              <td><button class=move|| if stars.get().get(i).copied().unwrap_or(false) {"star-btn on"} else {"star-btn"} aria-label="Toggle star"
                                on:click=move|ev| { ev.stop_propagation(); stars.update(|v| { if i>=v.len() { v.resize(i+1,false); } v[i]=!v[i]; }); }><Icon name="star"/></button></td>
                              <td>{k.subject}</td>
                              <td><em class=format!("status-pill {}",kind)>{k.status}</em></td>
                              <td class="nowrap">{k.start}</td><td class="nowrap">{k.end}</td><td>{k.user}</td>
                            </tr>
                          }}).collect_view()}
                        </tbody>
                      </table></div>
                      <div class="knowledge-foot">
                        <button class="mini-chip blue" on:click=move|_| open("starred",0)>{move|| format!("{} Executed", know_list.get().iter().filter(|k|k.status=="Executed").count())}</button>
                        <button class="mini-chip coral" on:click=go("calendar")>{move|| format!("{} Scheduled", know_list.get().iter().filter(|k|k.status=="Scheduled").count())}</button>
                        <button class="mini-chip" on:click=move|_| open_form("add-know",0)>{move|| format!("{} panduan · + tambah", know_list.get().len())}</button>
                        <p>"Panduan onboarding paling sering dibuka tim support (demo)."</p>
                      </div>
                      <ul class="ticket-activity">
                        <li><i class="dot blue"></i><span><b>"Follow-up quote"</b>" — template WhatsApp + email untuk peluang Negosiasi"</span><time>"12x dibuka"</time></li>
                        <li class="clickable" on:click=move|_| open("know",2)><i class="dot pink"></i><span><b>"Playbook SLA"</b>" — eskalasi case prioritas tinggi di bawah 2 jam"</span><time>"9x dibuka"</time></li>
                        <li class="clickable" on:click=move|_| open("know",3)><i class="dot grey"></i><span><b>"Onboarding admin"</b>" — checklist akun, role, dan training cabang"</span><time>"7x dibuka"</time></li>
                      </ul>
                    </div>

                    <div class="panel panel-blue tickets">
                      <div class="panel-head"><h2 class="panel-title">"Support Ticket Journey"</h2>
                        <div class="board-tools">
                          <button class="circle-btn outline" aria-label="Add ticket" on:click=move|_| open_form("add-case",0)><Icon name="plus"/></button>
                          <button class="circle-btn outline" aria-label="Share tickets" on:click=move|_| { copied.set(false); open("share",0); }><Icon name="share"/></button>
                          <button class="circle-btn outline" aria-label="Ticket calendar" on:click=go("calendar")><Icon name="cal"/></button>
                        </div></div>
                      <div class="donuts">
                        <button class="donut-box" title="Executed: 5 tickets" aria-label="Lihat tiket executed" on:click=move|_| open("donut",0)>
                          <span class="donut-bubble">"5"</span>
                          <svg viewBox="0 0 200 200" class="donut-svg blue"><circle class="donut-track" cx="100" cy="100" r="78"/><circle class="donut-arc" cx="100" cy="100" r="78"/></svg>
                          <span class="donut-label">"Executed"</span>
                        </button>
                        <button class="donut-box big" title="Active: 7 tickets" aria-label="Lihat tiket aktif" on:click=move|_| open("donut",1)>
                          <span class="donut-bubble">"7"</span>
                          <svg viewBox="0 0 200 200" class="donut-svg red"><circle class="donut-track" cx="100" cy="100" r="78"/><circle class="donut-arc" cx="100" cy="100" r="78"/></svg>
                          <span class="donut-label">"Active"</span>
                        </button>
                      </div>
                      <div class="ticket-stats">
                        <button on:click=go("cases")><b>"12"</b><span>"Total tiket"</span></button>
                        <button on:click=go("reports")><b>"92%"</b><span>"Tepat SLA"</span></button>
                        <button on:click=go("reports")><b>"1,4 jam"</b><span>"Rata-rata respon"</span></button>
                      </div>
                      <ul class="ticket-activity">
                        <li class="clickable" on:click=move|_| open("case",104)><i class="dot pink"></i><span><b>"Case #104"</b>" data stok tidak sinkron — sisa SLA 1 jam"</span><time>"Baru saja"</time></li>
                        <li class="clickable" on:click=move|_| open("case",101)><i class="dot blue"></i><span><b>"Case #101"</b>" export Excel selesai ditangani Rezi"</span><time>"2 jam lalu"</time></li>
                        <li class="clickable" on:click=move|_| open("event",3)><i class="dot grey"></i><span><b>"Training admin"</b>" Klinik Sehat Bersama terjadwal besok"</span><time>"Besok"</time></li>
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
                  <button class="circle-btn" aria-label="Add case" on:click=move|_| open_form("add-case",0)><Icon name="plus"/></button>
                  <button class="circle-btn" aria-label="Share" on:click=move|_| { copied.set(false); open("share",0); }><Icon name="share"/></button>
                  <button class="circle-btn" aria-label="Calendar" on:click=move|_| mobile.set(2)><Icon name="cal"/></button>
                </div>
              </div>
              <div class="m-strip" aria-label="Quick actions">
                <button class="circle-btn" aria-label="Search" on:click=move|_| search_open.set(true)><Icon name="search"/></button>
                <button class="circle-btn" aria-label="Relationship" on:click=move|_| open("team",0)><Icon name="share2"/></button>
                <button class="circle-btn filled-star" aria-label="Starred" on:click=move|_| open("starred",0)><Icon name="star"/></button>
                <button class="circle-btn" aria-label="Mobile" on:click=move|_| open("mobile",0)><Icon name="phone"/></button>
                <button class="circle-btn" aria-label="Database pelanggan" on:click=move|_| open("team",0)><Icon name="db"/></button>
                <button class="circle-btn" aria-label="Kirim quote" on:click=move|_| open_form("add-quote",0)><Icon name="send"/></button>
              </div>
              <h1 class="m-title">"New Case"<br/>"Management"</h1>
              <div class="m-case-card">
                <div class="alloc" on:click=move|_| open("task",0)>
                  <div class="alloc-top"><Avatar name="Sari Wulandari" color="#83A2DB" size="md"/>
                    <span class="row-tools"><Icon name="checkcheck"/><button class="circle-btn outline sm" aria-label="Schedule" on:click=move|ev| { ev.stop_propagation(); open_form("schedule",0); }><Icon name="cal"/></button></span></div>
                  <p class="task-label active">"Allocate Case to User!"</p>
                </div>
                <span class="m-connector-dot"></span>
                <div class="alloc" on:click=move|_| open("task",1)>
                  <div class="alloc-top"><Avatar name="Sari Wulandari" color="#83A2DB" size="md"/>
                    <span class="row-tools"><Icon name="checkcheck"/><button class="circle-btn outline sm" aria-label="Schedule" on:click=move|ev| { ev.stop_propagation(); open_form("schedule",0); }><Icon name="cal"/></button></span></div>
                  <p class="task-label active">"Acknowledge Case receipt to customer!"</p>
                </div>
              </div>
              <div class="m-chips">
                <div class="m-chip clickable" role="button" on:click=move|_| open("task",2)><Avatar name="Rina Amelia" color="#E8B86D" size="sm"/><span>"Identify Issue Category"</span><Icon name="checkcheck"/><button class="circle-btn outline sm" aria-label="Schedule" on:click=move|ev| { ev.stop_propagation(); open_form("schedule",0); }><Icon name="cal"/></button></div>
                <div class="m-chip clickable" role="button" on:click=move|_| open("task",4)><Avatar name="Maya Kusuma" color="#B49AD9" size="sm"/><span>"Identify Issue Impact"</span><Icon name="checkcheck"/><button class="circle-btn outline sm" aria-label="Schedule" on:click=move|ev| { ev.stop_propagation(); open_form("schedule",0); }><Icon name="cal"/></button></div>
              </div>
              <div class="m-pills">
                <button class="m-pill dark" on:click=move|_| mobile.set(2)>
                  <Avatar name="Intan Permata" color="#5B74A8" size="sm"/><span>"Allocate to Resolution Team"</span><Icon name="dots"/>
                </button>
                <button class="m-pill light" on:click=move|_| open("task",6)><Avatar name="Fajar Nugroho" color="#10141A" size="sm"/><span>"Advise Customer…"</span></button>
              </div>
              <nav class="m-dock" aria-label="Dock">
                <button class="circle-btn" aria-label="Add case" on:click=move|_| open_form("add-case",0)><Icon name="plus"/></button>
                <button class="circle-btn" aria-label="Share" on:click=move|_| { copied.set(false); open("share",0); }><Icon name="share"/></button>
                <button class="circle-btn black" aria-label="Scheduled assignments" on:click=move|_| mobile.set(2)><Icon name="cal"/></button>
              </nav>
            </section>}.into_any(),
            2 => view!{
            <section class="m-screen">
              <div class="m-top">
                <button class="circle-btn" aria-label="Back" on:click=move|_| mobile.set(1)><Icon name="chev-l"/></button>
                <div class="m-top-right">
                  <button class="circle-btn" aria-label="Add assignment" on:click=move|_| open_form("add-event",0)><Icon name="plus"/></button>
                  <button class="circle-btn" aria-label="Share" on:click=move|_| { copied.set(false); open("share",0); }><Icon name="share"/></button>
                  <button class="circle-btn" aria-label="Calendar" on:click=move|_| open_form("schedule",0)><Icon name="cal"/></button>
                </div>
              </div>
              <div class="m-sched-head">
                <h1 class="m-title">"Scheduled"<br/>"Assignments"</h1>
                <Avatar name="Intan Permata" color="#5B74A8" size="lg"/>
              </div>
              <div class="m-assign-row clickable" on:click=move|_| open("know",1)><span class="grip">"⠿"</span><b>"Design Sprint"</b>
                <em class="status-pill blue">"Executed"</em>
                <button class="circle-btn outline sm" aria-label="Schedule" on:click=move|ev| { ev.stop_propagation(); open_form("schedule",0); }><Icon name="cal"/></button>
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
                  <button class="m-check" aria-label="Confirm dates" on:click=move|_| {
                    event_list.update(|v| { let nid=v.iter().map(|x|x.id).max().unwrap_or(0)+1;
                      v.push(Event{id:nid,day:leak(format!("Okt {}-{}",cal_start.get(),cal_end.get())),
                        title:"Allocate to Resolution Team",company:"Assignment mobile",time:"09.00"}); });
                    toast.set("Assignment disimpan ke Calendar (demo)".into()); mobile.set(1);
                  }><Icon name="check"/></button>
                </div>
              </div>

              <div class="m-assign-row clickable" on:click=move|_| open("know",2)><span class="grip">"⠿"</span><b>"Meeting Lead"</b>
                <em class="status-pill coral">"Scheduled"</em>
                <button class="circle-btn outline sm" aria-label="Schedule" on:click=move|ev| { ev.stop_propagation(); open_form("schedule",0); }><Icon name="cal"/></button>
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
                  <button class="avatar-btn" aria-label="Profil dan pengaturan" on:click=move|_| profile_open.update(|v| *v=!*v)>
                    <Avatar name="Rezi Palifta" color="#10141A" size="md"/></button>
                </div>
              </div>
              <h1 class="m-title">"Customer"<br/>"Journeys"</h1>

              <article class="m-project" on:click=move|_| mobile.set(1)>
                <div class="m-project-head"><h2>"Brand Identity"</h2>
                  <span class="row-tools"><button class="circle-btn outline sm" aria-label="Edit proyek"
                    on:click=move|ev| { ev.stop_propagation(); open("project",0); }><Icon name="pencil"/></button>
                  <button class="circle-btn outline sm" aria-label="Calendar"
                    on:click=move|ev| { ev.stop_propagation(); mobile.set(2); }><Icon name="cal"/></button></span></div>
                <div class="m-avatars">
                  {[("Fajar Nugroho","#CE6969","1","red"),("Budi Santoso","#8a8f98","3","grey"),
                    ("Sari Wulandari","#83A2DB","8","blue"),("Andi Pratama","#8a8f98","2","grey"),
                    ("Rina Amelia","#E8B86D","4","orange")]
                    .into_iter().map(|(n,c,b,k)| view!{<Avatar name=n color=c size="md" badge=(b,k)/>}).collect_view()}
                </div>
                <p class="m-alloc-label">"Task allocation"</p>
                <div class="m-segments"><i class="seg blue"></i><i class="seg yellow"></i><i class="seg orange"></i><i class="seg red"></i></div>
                <div class="m-stats">
                  <div><b class="count"><CountUp target=134 delay_ms=600/><small>" hrs."</small></b><span>"Lead time"</span></div>
                  <div><b class="count"><CountUp target=12310 delay_ms=750 comma=true/><small>" $"</small></b><span>"Development budget"</span></div>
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
                <b><CountUp target=42110 delay_ms=1000 comma=true/>" $"</b></div>
              </article>

              {move || if fab_open.get() { view!{
                <div class="m-fab-menu">
                  <button on:click=move|_| { fab_open.set(false); open_form("add-case",0); }>"New Case"</button>
                  <button on:click=move|_| { fab_open.set(false); open_form("add-cust",0); }>"New Lead"</button>
                  <button on:click=move|_| { fab_open.set(false); open_form("add-quote",0); }>"New Quote"</button>
                  <button on:click=move|_| { fab_open.set(false); mobile.set(2); }>"Assignment"</button>
                  <button on:click=move|_| { fab_open.set(false); search_open.set(true); }>"Cari…"</button>
                  <button on:click=move|_| { fab_open.set(false); open("settings",0); }>"Pengaturan"</button>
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
            <div class="drawer-actions">
              <button class="btn dark" on:click=move|_| { open_form("schedule",0); f2.set(c.company.into()); }>"Jadwalkan Follow-up"</button>
              <button class="btn ghost" on:click=move|_| { open_form("add-case",0); f2.set(c.company.into()); }>"Buat Case"</button>
              <button class="btn ghost" on:click=move|_| { open_form("add-quote",0); f2.set(c.company.into()); }>"Buat Quote"</button>
              <button class="btn ghost" on:click=move|_| open_form("edit-cust",c.id)>"Edit Pelanggan"</button>
              <button class="btn ghost danger-text" on:click=move|_| confirm_del.set(Some(("cust".into(),c.id,c.name.into())))>"Hapus Pelanggan"</button>
            </div>
          </aside>
        </div>
      })}
      {move || panel.get().map(|kind| {
        let is_mail = kind=="mail";
        let items = inbox_items(is_mail);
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
                <li class="clickable" style=format!("animation-delay:{}ms", i*110)
                  on:click=move|_| { panel.set(None); open(if is_mail {"message"} else {"notif"}, i); }>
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
      {move || if profile_open.get() { view!{
        <div class="panel-backdrop" on:click=move|_| profile_open.set(false)>
          <aside class="profile-menu" role="menu" on:click=move|ev| ev.stop_propagation()>
            <div class="profile-head"><Avatar name="Rezi Palifta" color="#10141A" size="md"/>
              <div><b>"Rezi Palifta"</b><span>"Owner · ZeeCRM Demo"</span></div></div>
            <button on:click=move|_| { profile_open.set(false); open("profile",0); }>"Profil Saya"</button>
            <button on:click=move|_| { profile_open.set(false); open("settings",0); }>"Pengaturan"</button>
            <button on:click=move|_| { profile_open.set(false); open("starred",0); }>"Starred"</button>
            <button on:click=move|_| { profile_open.set(false); open("archive",0); }>"Arsip & Riwayat Hapus"</button>
            <button on:click=move|_| { profile_open.set(false); open("help",0); }>"Bantuan"</button>
            <button on:click=move|_| { dark.update(|v| *v=!*v); profile_open.set(false); }>{move|| if dark.get() {"Mode Terang"} else {"Mode Gelap"}}</button>
            <button class="danger" on:click=move|_| { profile_open.set(false); page.set("landing".into()); }>"Keluar ke Landing"</button>
          </aside>
        </div>}.into_any() } else { view!{<span></span>}.into_any() }}

      {move || if search_open.get() { view!{
        <div class="modal-backdrop" on:click=move|_| search_open.set(false)>
          <div class="search-sheet" role="dialog" aria-label="Pencarian" on:click=move|ev| ev.stop_propagation()>
            <div class="search-bar"><Icon name="search"/>
              <input placeholder="Cari pelanggan, peluang, case, quote…" prop:value=move||search_q.get()
                on:input=move|ev| search_q.set(event_target_value(&ev))/>
              <button class="circle-btn outline sm" aria-label="Tutup pencarian" on:click=move|_| search_open.set(false)><Icon name="x"/></button>
            </div>
            <div class="search-results">
              {move || { let q = search_q.get().to_lowercase();
                let mut rows: Vec<AnyView> = Vec::new();
                for c in cust.get().into_iter().filter(|c| q.is_empty()||c.name.to_lowercase().contains(&q)||c.company.to_lowercase().contains(&q)) {
                  let id=c.id;
                  rows.push(view!{<button class="search-row" on:click=move|_| { search_open.set(false); selected.set(Some(id)); }>
                    <Avatar name=c.name color=c.color size="sm"/><span><b>{c.name}</b><small>{c.company}" · Pelanggan"</small></span></button>}.into_any());
                }
                for o in opp.get().into_iter().filter(|o| !q.is_empty()&&(o.title.to_lowercase().contains(&q)||o.company.to_lowercase().contains(&q))) {
                  let id=o.id;
                  rows.push(view!{<button class="search-row" on:click=move|_| { search_open.set(false); open("opp",id); }>
                    <span class="search-ico"><Icon name="db"/></span><span><b>{o.title}</b><small>{o.company}" · Peluang "{money(o.amount)}</small></span></button>}.into_any());
                }
                for c in case_list.get().into_iter().filter(|c| !q.is_empty()&&(c.title.to_lowercase().contains(&q)||c.company.to_lowercase().contains(&q))) {
                  let id=c.id;
                  rows.push(view!{<button class="search-row" on:click=move|_| { search_open.set(false); open("case",id); }>
                    <span class="search-ico"><Icon name="alert"/></span><span><b>{c.title}</b><small>{c.company}" · Case #"{c.id}</small></span></button>}.into_any());
                }
                for qt in quote_list.get().into_iter().filter(|x| !q.is_empty()&&(x.title.to_lowercase().contains(&q)||x.company.to_lowercase().contains(&q)||x.no.to_lowercase().contains(&q))) {
                  let id=qt.id;
                  rows.push(view!{<button class="search-row" on:click=move|_| { search_open.set(false); open("quote",id); }>
                    <span class="search-ico"><Icon name="send"/></span><span><b>{qt.title}</b><small>{qt.no}" · "{qt.company}</small></span></button>}.into_any());
                }
                if rows.is_empty() { rows.push(view!{<p class="hint pad">"Tidak ada hasil untuk pencarian itu."</p>}.into_any()); }
                rows.into_iter().collect_view()
              }}
            </div>
            <div class="search-quick">
              <button on:click=move|_| { search_open.set(false); open_form("add-cust",0); }>"+ Pelanggan"</button>
              <button on:click=move|_| { search_open.set(false); open_form("add-case",0); }>"+ Case"</button>
              <button on:click=move|_| { search_open.set(false); open_form("add-opp",0); }>"+ Peluang"</button>
              <button on:click=move|_| { search_open.set(false); open_form("add-quote",0); }>"+ Quote"</button>
            </div>
          </div>
        </div>}.into_any() } else { view!{<span></span>}.into_any() }}

      {move || modal.get().map(|(kind,id)| {
        let is_form = kind.starts_with("add-") || kind.starts_with("edit-") || kind=="schedule";
        let form_title = match kind.as_str() {
          "add-cust"=>"Tambah Pelanggan","edit-cust"=>"Edit Pelanggan",
          "add-opp"=>"Tambah Peluang","edit-opp"=>"Edit Peluang",
          "add-case"=>"Tambah Case","edit-case"=>"Edit Case",
          "add-quote"=>"Tambah Quote","edit-quote"=>"Edit Quote",
          "add-event"=>"Tambah Jadwal","edit-event"=>"Edit Jadwal",
          "add-know"=>"Tambah Panduan","edit-know"=>"Edit Panduan",
          "add-task"=>"Tambah Tugas","schedule"=>"Jadwalkan Follow-up",
          _=>"",
        };
        let labels: (&str,&str,&str,&str) = match kind.as_str() {
          "add-cust"|"edit-cust"=>("Nama kontak","Perusahaan","Kota","Status (Baru/Aktif/Follow-up/Berisiko)"),
          "add-opp"|"edit-opp"=>("Judul peluang","Perusahaan","Nilai (juta Rp)","Owner"),
          "add-case"|"edit-case"=>("Judul case","Perusahaan","Prioritas (Tinggi/Sedang/Rendah)","Penugasan"),
          "add-quote"|"edit-quote"=>("Judul quote","Perusahaan","Nilai (mis. Rp50 jt)","Status (Draft/Terkirim/Negosiasi/Disetujui)"),
          "add-event"|"edit-event"=>("Judul jadwal","Perusahaan","Hari","Jam (WIB)"),
          "add-know"|"edit-know"=>("Subject panduan","Assigned user","Status (Executed/Scheduled)","Tanggal mulai"),
          "schedule"=>("Judul follow-up","Perusahaan","Hari / tanggal","Jam (WIB)"),
          "add-task"=>("Nama tugas","Penugasan","",""),
          _=>("","","",""),
        };
        let save_kind = kind.clone();
        let content: AnyView = if is_form {
          view!{<div>
            <h2 class="modal-title">{form_title}</h2>
            <p class="hint">"Data dummy, hanya tersimpan di sesi demo ini."</p>
            <div class="modal-form">
              <label>{labels.0}<input prop:value=move||f1.get() on:input=move|ev|f1.set(event_target_value(&ev))/></label>
              <label>{labels.1}<input prop:value=move||f2.get() on:input=move|ev|f2.set(event_target_value(&ev))/></label>
              {if labels.2.is_empty() { view!{<span></span>}.into_any() } else { view!{
                <label>{labels.2}<input prop:value=move||f3.get() on:input=move|ev|f3.set(event_target_value(&ev))/></label>}.into_any() }}
              {if labels.3.is_empty() { view!{<span></span>}.into_any() } else { view!{
                <label>{labels.3}<input prop:value=move||f4.get() on:input=move|ev|f4.set(event_target_value(&ev))/></label>}.into_any() }}
            </div>
            <div class="modal-actions">
              <button class="btn ghost" on:click=move|_| modal.set(None)>"Batal"</button>
              <button class="btn dark" on:click=move|_| {
                if f1.get().trim().is_empty() { toast.set("Judul / nama wajib diisi".into()); return; }
                let (a,b,c,d) = (leak(f1.get()), leak(f2.get()), leak(f3.get()), leak(f4.get()));
                match save_kind.as_str() {
                  "add-cust" => { cust.update(|v| { let nid=v.iter().map(|x|x.id).max().unwrap_or(0)+1;
                    v.push(Customer{id:nid,name:a,company:b,city:c,segment:"Baru",value:"Rp0",status:d,owner:"Rezi",color:"#83A2DB"}); });
                    page.set("leads".into()); toast.set("Pelanggan ditambahkan".into()); }
                  "edit-cust" => { cust.update(|v| if let Some(x)=v.iter_mut().find(|x|x.id==id){x.name=a;x.company=b;x.city=c;x.status=d;});
                    toast.set("Pelanggan diperbarui".into()); }
                  "add-opp" => { let amt=c.parse::<i64>().unwrap_or(50);
                    opp.update(|v| { let nid=v.iter().map(|x|x.id).max().unwrap_or(0)+1;
                    v.push(Opp{id:nid,title:a,company:b,amount:amt,stage:0,prob:20,owner:d}); });
                    page.set("opportunities".into()); toast.set("Peluang ditambahkan ke tahap Lead".into()); }
                  "edit-opp" => { let amt=c.parse::<i64>().unwrap_or(50);
                    opp.update(|v| if let Some(x)=v.iter_mut().find(|x|x.id==id){x.title=a;x.company=b;x.amount=amt;x.owner=d;});
                    toast.set("Peluang diperbarui".into()); }
                  "add-case" => { case_list.update(|v| { let nid=v.iter().map(|x|x.id).max().unwrap_or(100)+1;
                    v.push(Case{id:nid,title:a,company:b,priority:c,status:"Baru",assignee:d,sla:"4 jam"}); });
                    page.set("cases".into()); toast.set("Case baru dibuat".into()); }
                  "edit-case" => { case_list.update(|v| if let Some(x)=v.iter_mut().find(|x|x.id==id){x.title=a;x.company=b;x.priority=c;x.assignee=d;});
                    toast.set("Case diperbarui".into()); }
                  "add-quote" => { quote_list.update(|v| { let nid=v.iter().map(|x|x.id).max().unwrap_or(0)+1;
                    v.push(Quote{id:nid,no:leak(format!("Q-2026-{:03}",14+nid)),company:b,title:a,amount:c,status:d}); });
                    page.set("quotes".into()); toast.set("Quote ditambahkan".into()); }
                  "edit-quote" => { quote_list.update(|v| if let Some(x)=v.iter_mut().find(|x|x.id==id){x.title=a;x.company=b;x.amount=c;x.status=d;});
                    toast.set("Quote diperbarui".into()); }
                  "add-event"|"schedule" => { event_list.update(|v| { let nid=v.iter().map(|x|x.id).max().unwrap_or(0)+1;
                    v.push(Event{id:nid,day:c,title:a,company:b,time:d}); });
                    if save_kind=="add-event" { page.set("calendar".into()); }
                    toast.set("Jadwal ditambahkan ke Calendar".into()); }
                  "edit-event" => { event_list.update(|v| if let Some(x)=v.iter_mut().find(|x|x.id==id){x.title=a;x.company=b;x.day=c;x.time=d;});
                    toast.set("Jadwal diperbarui".into()); }
                  "add-know" => { know_list.update(|v| { let nid=v.iter().map(|x|x.id).max().unwrap_or(0)+1;
                    v.push(Know{id:nid,subject:a,status:c,start:d,end:"—",user:b}); });
                    stars.update(|v| v.push(false));
                    page.set("journeys".into()); toast.set("Panduan ditambahkan".into()); }
                  "edit-know" => { know_list.update(|v| if let Some(x)=v.iter_mut().find(|x|x.id==id){x.subject=a;x.user=b;x.status=c;x.start=d;});
                    toast.set("Panduan diperbarui".into()); }
                  "add-task" => { extra.update(|v| v.push(f1.get())); toast.set("Tugas ditambahkan".into()); }
                  _ => {}
                }
                modal.set(None);
              }>"Simpan"</button>
            </div>
          </div>}.into_any()
        } else {
          match kind.as_str() {
          "task" => {
            let (label, who) = if id>=100 {
              (extra.get().get(id-100).cloned().unwrap_or_else(||"Tugas baru".into()), "Rezi")
            } else { (TASK_LABELS[id.min(11)].to_string(), "Tim Resolution") };
            let active = if id<12 { tasks.get()[id] } else { false };
            view!{<div>
              <span class="pill blue">"DETAIL TUGAS"</span>
              <h2 class="modal-title">{label}</h2>
              <dl class="detail-dl">
                <div><dt>"Penugasan"</dt><dd>{who}</dd></div>
                <div><dt>"Status"</dt><dd>{if active {"Aktif / sedang dikerjakan"} else {"Menunggu / belum aktif"}}</dd></div>
                <div><dt>"Alur"</dt><dd>"Customer Journeys · New Case Management"</dd></div>
              </dl>
              <p class="hint">"Tugas ini bagian dari alur case dummy. Tandai selesai, jadwalkan, atau buka daftar cases untuk tindak lanjut."</p>
              <div class="modal-actions wrap">
                {if id<12 { view!{<button class="btn dark" on:click=move|_| { tasks.update(|v| v[id]=!v[id]); modal.set(None); toast.set("Status tugas diperbarui".into()); }>
                  {if active {"Tandai Menunggu"} else {"Tandai Aktif / Selesai"}}</button>}.into_any() } else { view!{<span></span>}.into_any() }}
                <button class="btn ghost" on:click=move|_| open_form("schedule",0)>"Jadwalkan"</button>
                <button class="btn ghost" on:click=move|_| { modal.set(None); page.set("cases".into()); }>"Lihat Cases"</button>
              </div>
            </div>}.into_any()
          }
          "tile" => view!{<div>
            <span class="pill blue">"NEW TASK"</span>
            <h2 class="modal-title">{TILE_LABELS[id.min(5)]}</h2>
            <p class="hint">"Tahap tindak lanjut setelah estimasi resolusi disampaikan ke pelanggan (dummy). Buat case baru dari tahap ini atau lihat cases yang sedang berjalan."</p>
            <div class="modal-actions wrap">
              <button class="btn dark" on:click=move|_| { open_form("add-case",0); f1.set(TILE_LABELS[id.min(5)].to_string()); }>"Buat Case dari Tahap Ini"</button>
              <button class="btn ghost" on:click=move|_| { modal.set(None); page.set("cases".into()); }>"Lihat Cases"</button>
              <button class="btn ghost" on:click=move|_| open_form("schedule",0)>"Jadwalkan"</button>
            </div>
          </div>}.into_any(),
          "donut" => {
            let executed = id==0;
            let rows = case_list.get().into_iter().filter(|c| if executed {c.status=="Selesai"} else {c.status!="Selesai"}).collect::<Vec<_>>();
            view!{<div>
              <span class="pill blue">"SUPPORT TICKET JOURNEY"</span>
              <h2 class="modal-title">{if executed {"Executed — 5 tiket"} else {"Active — 7 tiket"}}</h2>
              <p class="hint">"Ringkasan donut dummy. Case yang sedang tercatat di sistem:"</p>
              <div class="modal-list">
                {rows.into_iter().map(|c| { let cid=c.id; view!{
                  <button class="search-row" on:click=move|_| open("case",cid)>
                    <span class="search-ico"><Icon name="alert"/></span>
                    <span><b>{c.title}</b><small>{c.company}" · "{c.status}" · SLA "{c.sla}</small></span>
                  </button> }}).collect_view()}
              </div>
              <div class="modal-actions"><button class="btn dark" on:click=move|_| { modal.set(None); page.set("cases".into()); }>"Buka Menu Cases"</button></div>
            </div>}.into_any()
          }
          "opp" => {
            let o = opp.get().into_iter().find(|x|x.id==id);
            match o { Some(o) => view!{<div>
              <span class="pill blue">"PELUANG · "{STAGES[o.stage]}</span>
              <h2 class="modal-title">{o.title}</h2>
              <dl class="detail-dl">
                <div><dt>"Perusahaan"</dt><dd>{o.company}</dd></div>
                <div><dt>"Nilai"</dt><dd>{money(o.amount)}</dd></div>
                <div><dt>"Probabilitas"</dt><dd>{format!("{}%",o.prob)}</dd></div>
                <div><dt>"Owner"</dt><dd>{o.owner}</dd></div>
              </dl>
              <div class="modal-actions wrap">
                <button class="btn dark" on:click=move|_| { open_form("add-quote",0); f1.set(o.title.into()); f2.set(o.company.into()); f3.set(money(o.amount)); }>"Buat Quote"</button>
                <button class="btn ghost" on:click=move|_| open_form("edit-opp",id)>"Edit"</button>
                <button class="btn ghost danger-text" on:click=move|_| confirm_del.set(Some(("opp".into(),id,o.title.into())))>"Hapus"</button>
              </div>
            </div>}.into_any(), None => view!{<p>"Peluang tidak ditemukan."</p>}.into_any() }
          }
          "case" => {
            let c = case_list.get().into_iter().find(|x|x.id==id);
            match c { Some(c) => view!{<div>
              <span class="pill pink">"CASE #"{c.id}" · "{c.priority}</span>
              <h2 class="modal-title">{c.title}</h2>
              <dl class="detail-dl">
                <div><dt>"Perusahaan"</dt><dd>{c.company}</dd></div>
                <div><dt>"Status"</dt><dd>{c.status}</dd></div>
                <div><dt>"Penugasan"</dt><dd>{c.assignee}</dd></div>
                <div><dt>"SLA"</dt><dd>{c.sla}</dd></div>
              </dl>
              <div class="modal-actions wrap">
                <button class="btn dark" on:click=move|_| {
                  case_list.update(|v| if let Some(x)=v.iter_mut().find(|x|x.id==id){
                    x.status = match x.status { "Baru"=>"Proses","Proses"=>"Menunggu","Menunggu"=>"Terjadwal","Terjadwal"=>"Selesai",_=>"Baru" };
                  }); modal.set(None); toast.set("Status case diperbarui".into());
                }>"Majukan Status"</button>
                <button class="btn ghost" on:click=move|_| open_form("schedule",0)>"Jadwalkan"</button>
                <button class="btn ghost" on:click=move|_| open_form("edit-case",id)>"Edit"</button>
                <button class="btn ghost danger-text" on:click=move|_| confirm_del.set(Some(("case".into(),id,c.title.into())))>"Hapus"</button>
              </div>
            </div>}.into_any(), None => view!{<p>"Case tidak ditemukan."</p>}.into_any() }
          }
          "quote" => {
            let q = quote_list.get().into_iter().find(|x|x.id==id);
            match q { Some(q) => view!{<div>
              <span class="pill blue">{q.no}" · "{q.status}</span>
              <h2 class="modal-title">{q.title}</h2>
              <dl class="detail-dl">
                <div><dt>"Perusahaan"</dt><dd>{q.company}</dd></div>
                <div><dt>"Nilai"</dt><dd>{q.amount}</dd></div>
                <div><dt>"Status"</dt><dd>{q.status}</dd></div>
                <div><dt>"Berlaku"</dt><dd>"14 hari (dummy)"</dd></div>
              </dl>
              <div class="modal-actions wrap">
                <button class="btn dark" on:click=move|_| {
                  quote_list.update(|v| if let Some(x)=v.iter_mut().find(|x|x.id==id){x.status="Terkirim";});
                  modal.set(None); toast.set("Quote ditandai terkirim ke pelanggan (demo)".into());
                }>"Kirim Quote"</button>
                <button class="btn ghost" on:click=move|_| open_form("schedule",0)>"Jadwalkan Follow-up"</button>
                <button class="btn ghost" on:click=move|_| open_form("edit-quote",id)>"Edit"</button>
                <button class="btn ghost danger-text" on:click=move|_| confirm_del.set(Some(("quote".into(),id,q.title.into())))>"Hapus"</button>
              </div>
            </div>}.into_any(), None => view!{<p>"Quote tidak ditemukan."</p>}.into_any() }
          }
          "event" => {
            let e = event_list.get().into_iter().find(|x|x.id==id);
            match e { Some(e) => view!{<div>
              <span class="pill blue">"JADWAL · "{e.day}" "{e.time}" WIB"</span>
              <h2 class="modal-title">{e.title}</h2>
              <dl class="detail-dl">
                <div><dt>"Perusahaan"</dt><dd>{e.company}</dd></div>
                <div><dt>"Hari"</dt><dd>{e.day}</dd></div>
                <div><dt>"Jam"</dt><dd>{e.time}" WIB"</dd></div>
              </dl>
              <div class="modal-actions wrap">
                <button class="btn dark" on:click=move|_| { modal.set(None); page.set("calendar".into()); }>"Buka Calendar"</button>
                <button class="btn ghost" on:click=move|_| open_form("edit-event",id)>"Edit"</button>
                <button class="btn ghost danger-text" on:click=move|_| confirm_del.set(Some(("event".into(),id,e.title.into())))>"Hapus"</button>
              </div>
            </div>}.into_any(), None => view!{<p>"Jadwal tidak ditemukan."</p>}.into_any() }
          }
          "know" => {
            let k = know_list.get().into_iter().find(|x|x.id==id);
            match k { Some(k) => view!{<div>
              <span class="pill blue">"SUGGESTED KNOWLEDGE · "{k.status}</span>
              <h2 class="modal-title">{k.subject}</h2>
              <dl class="detail-dl">
                <div><dt>"Assigned user"</dt><dd>{k.user}</dd></div>
                <div><dt>"Mulai"</dt><dd>{k.start}</dd></div>
                <div><dt>"Selesai"</dt><dd>{k.end}</dd></div>
              </dl>
              <p class="hint">"Panduan dummy untuk tim support. Tandai bintang supaya muncul di menu Starred."</p>
              <div class="modal-actions wrap">
                <button class="btn dark" on:click=move|_| open("starred",0)>"Lihat Starred"</button>
                <button class="btn ghost" on:click=move|_| open_form("edit-know",id)>"Edit"</button>
                <button class="btn ghost danger-text" on:click=move|_| confirm_del.set(Some(("know".into(),id,k.subject.into())))>"Hapus"</button>
              </div>
            </div>}.into_any(), None => view!{<p>"Panduan tidak ditemukan."</p>}.into_any() }
          }
          "message"|"notif" => {
            let items = inbox_items(kind=="message");
            let (n,col,title,desc,time) = items[id.min(2)];
            view!{<div>
              <span class="pill blue">{if kind=="message" {"PESAN PELANGGAN"} else {"NOTIFIKASI"}}" · "{time}</span>
              <div class="modal-person"><Avatar name=n color=col size="md"/><div><h2 class="modal-title sm">{title}</h2><p class="hint">{n}</p></div></div>
              <p class="modal-body">{desc}</p>
              <label class="modal-reply">"Balas (demo)"<textarea rows="3" placeholder="Tulis balasan…" prop:value=move||reply.get()
                on:input=move|ev| reply.set(event_target_value(&ev))></textarea></label>
              <div class="modal-actions wrap">
                <button class="btn dark" on:click=move|_| {
                  if reply.get().trim().is_empty() { toast.set("Tulis balasan dulu ya".into()); return; }
                  reply.set(String::new()); modal.set(None); toast.set("Balasan terkirim (demo)".into());
                }>"Kirim Balasan"</button>
                <button class="btn ghost" on:click=move|_| { modal.set(None); page.set(if kind=="message" {"leads".into()} else {"cases".into()}); }>
                  {if kind=="message" {"Lihat Pelanggan"} else {"Lihat Cases"}}</button>
              </div>
            </div>}.into_any()
          }
          "share" => view!{<div>
            <span class="pill blue">"BAGIKAN"</span>
            <h2 class="modal-title">"Bagikan ZeeCRM Demo"</h2>
            <p class="hint">"Siapa pun dengan link ini bisa membuka demo dummy ZeeCRM."</p>
            <div class="share-row">
              <input readonly prop:value="https://rezipn.github.io/zeecrm/"/>
              <button class="btn dark" on:click=move|_| {
                if let Some(win) = leptos::web_sys::window() {
                  let _ = win.navigator().clipboard().write_text("https://rezipn.github.io/zeecrm/");
                }
                copied.set(true); toast.set("Link disalin".into());
              }>{move|| if copied.get() {"Tersalin ✓"} else {"Salin Link"}}</button>
            </div>
            <div class="modal-actions wrap">
              <a class="btn ghost" href="https://wa.me/?text=Demo%20ZeeCRM%3A%20https%3A%2F%2Frezipn.github.io%2Fzeecrm%2F" target="_blank" rel="noreferrer">"Kirim via WhatsApp"</a>
              <a class="btn ghost" href="mailto:?subject=Demo%20ZeeCRM&body=https%3A%2F%2Frezipn.github.io%2Fzeecrm%2F">"Kirim via Email"</a>
            </div>
          </div>}.into_any(),
          "profile" => view!{<div>
            <div class="modal-person"><Avatar name="Rezi Palifta" color="#10141A" size="lg"/>
              <div><h2 class="modal-title sm">"Rezi Palifta"</h2><p class="hint">"Owner · IT Inventory & Frontend Developer · Semarang / Demak"</p></div></div>
            <dl class="detail-dl">
              <div><dt>"Peran"</dt><dd>"Owner workspace demo"</dd></div>
              <div><dt>"Pelanggan dummy"</dt><dd>{move|| cust.get().len().to_string()}</dd></div>
              <div><dt>"Pipeline"</dt><dd>"Rp786 jt"</dd></div>
              <div><dt>"Stack"</dt><dd>"Rust · Leptos · WebAssembly"</dd></div>
            </dl>
            <div class="modal-actions wrap">
              <button class="btn dark" on:click=move|_| open("settings",0)>"Pengaturan"</button>
              <button class="btn ghost" on:click=move|_| { modal.set(None); page.set("landing".into()); }>"Lihat Landing"</button>
            </div>
          </div>}.into_any(),
          "settings" => view!{<div>
            <span class="pill blue">"PENGATURAN"</span>
            <h2 class="modal-title">"Pengaturan Demo"</h2>
            <div class="setting-rows">
              <button class="setting-row" on:click=move|_| dark.update(|v| *v=!*v)>
                <span><b>"Mode gelap"</b><small>"Tema dashboard terang / gelap"</small></span>
                <em class=move|| if dark.get() {"switch on"} else {"switch"}><i></i></em></button>
              <button class="setting-row" on:click=move|_| fast_anim.update(|v| *v=!*v)>
                <span><b>"Animasi cepat"</b><small>"Matikan untuk animasi slow seperti porto"</small></span>
                <em class=move|| if fast_anim.get() {"switch on"} else {"switch"}><i></i></em></button>
              <button class="setting-row" on:click=move|_| open("archive",0)>
                <span><b>"Arsip & riwayat hapus"</b><small>{move|| format!("{} item terarsip", archived.get().len())}</small></span><span>"›"</span></button>
              <button class="setting-row" on:click=move|_| open("help",0)>
                <span><b>"Bantuan"</b><small>"Cara memakai demo ZeeCRM"</small></span><span>"›"</span></button>
            </div>
            <div class="modal-actions"><button class="btn dark" on:click=move|_| { modal.set(None); toast.set("Pengaturan disimpan (demo)".into()); }>"Selesai"</button></div>
          </div>}.into_any(),
          "help" => view!{<div>
            <span class="pill blue">"BANTUAN"</span>
            <h2 class="modal-title">"Cara Memakai ZeeCRM"</h2>
            <ul class="help-list">
              <li><b>"Relationship"</b>" — alur Customer Journeys, klik tugas untuk aktif/menunggu, ikon kalender untuk jadwal, titik tiga untuk detail."</li>
              <li><b>"Leads"</b>" — database pelanggan, klik kartu untuk detail, edit, hapus, buat case/quote."</li>
              <li><b>"Opportunities"</b>" — pipeline, panah untuk geser tahap, klik kartu untuk detail."</li>
              <li><b>"Cases / Quotes / Calendar"</b>" — tambah, edit, hapus dengan konfirmasi, semua data dummy."</li>
              <li><b>"Pencarian"</b>" — ikon kaca pembesar mencari pelanggan, peluang, case, dan quote."</li>
              <li><b>"Kredit foto"</b>" — foto latar oleh Pawel Czerwinski via Unsplash."</li>
            </ul>
            <div class="modal-actions wrap">
              <button class="btn dark" on:click=move|_| { modal.set(None); page.set("journeys".into()); }>"Mulai dari Customer Journeys"</button>
              <button class="btn ghost" on:click=move|_| open("share",0)>"Bagikan Demo"</button>
            </div>
          </div>}.into_any(),
          "starred" => {
            let rows = know_list.get().into_iter().enumerate().filter(|(i,_)| stars.get().get(*i).copied().unwrap_or(false)).collect::<Vec<_>>();
            view!{<div>
              <span class="pill blue">"STARRED"</span>
              <h2 class="modal-title">"Panduan Berbintang"</h2>
              {if rows.is_empty() { view!{<p class="hint">"Belum ada panduan berbintang. Klik bintang di tabel Suggested Knowledge."</p>}.into_any() } else {
                view!{<div class="modal-list">{rows.into_iter().map(|(_,k)| { let kid=k.id; view!{
                  <button class="search-row" on:click=move|_| open("know",kid)>
                    <span class="search-ico"><Icon name="star"/></span>
                    <span><b>{k.subject}</b><small>{k.status}" · "{k.user}</small></span>
                  </button> }}).collect_view()}</div>}.into_any() }}
              <div class="modal-actions"><button class="btn dark" on:click=move|_| { modal.set(None); page.set("journeys".into()); }>"Ke Suggested Knowledge"</button></div>
            </div>}.into_any()
          }
          "archive" => view!{<div>
            <span class="pill blue">"ARSIP"</span>
            <h2 class="modal-title">"Arsip & Riwayat Hapus"</h2>
            {move || if archived.get().is_empty() {
              view!{<p class="hint">"Belum ada item yang dihapus di sesi demo ini."</p>}.into_any()
            } else {
              view!{<ul class="help-list">{archived.get().into_iter().map(|a| view!{<li>{a}</li>}).collect_view()}</ul>}.into_any()
            }}
            <div class="modal-actions wrap">
              <button class="btn ghost" on:click=move|_| { archived.set(Vec::new()); toast.set("Riwayat arsip dibersihkan".into()); }>"Bersihkan Riwayat"</button>
              <button class="btn dark" on:click=move|_| modal.set(None)>"Tutup"</button>
            </div>
          </div>}.into_any(),
          "mobile" => view!{<div>
            <span class="pill blue">"APLIKASI MOBILE"</span>
            <h2 class="modal-title">"ZeeCRM di HP"</h2>
            <p class="hint">"Buka link demo yang sama di HP atau kecilkan lebar browser di bawah 768px: tampil tiga layar Customer Journeys, New Case Management, dan Scheduled Assignments dengan dock dan tombol +."</p>
            <div class="modal-actions wrap">
              <button class="btn dark" on:click=move|_| open("share",0)>"Bagikan Link ke HP"</button>
              <button class="btn ghost" on:click=move|_| { mobile.set(1); modal.set(None); toast.set("Layar mobile: New Case Management".into()); }>"Siapkan Layar Cases"</button>
            </div>
          </div>}.into_any(),
          "team" => view!{<div>
            <span class="pill blue">"RELATIONSHIP"</span>
            <h2 class="modal-title">"Tim & Pelanggan"</h2>
            <div class="modal-list">
              {move || cust.get().into_iter().map(|c| { let cid=c.id; view!{
                <button class="search-row" on:click=move|_| { modal.set(None); selected.set(Some(cid)); }>
                  <Avatar name=c.name color=c.color size="sm"/>
                  <span><b>{c.name}</b><small>{c.company}" · "{c.status}</small></span>
                </button> }}).collect_view()}
            </div>
          </div>}.into_any(),
          "project" => view!{<div>
            <span class="pill blue">"PROYEK"</span>
            <h2 class="modal-title">"Brand Identity"</h2>
            <dl class="detail-dl">
              <div><dt>"Lead time"</dt><dd>"134 hrs."</dd></div>
              <div><dt>"Budget"</dt><dd>"12,310 $"</dd></div>
              <div><dt>"Team members"</dt><dd>"5"</dd></div>
              <div><dt>"Iterations"</dt><dd>"2"</dd></div>
            </dl>
            <div class="modal-actions wrap">
              <button class="btn dark" on:click=move|_| { modal.set(None); mobile.set(1); }>"Buka Cases Proyek"</button>
              <button class="btn ghost" on:click=move|_| open_form("schedule",0)>"Jadwalkan Review"</button>
            </div>
          </div>}.into_any(),
          "report" => view!{<div>
            <span class="pill blue">"LAPORAN DETAIL"</span>
            <h2 class="modal-title">"Ringkasan Kinerja Demo"</h2>
            <dl class="detail-dl">
              <div><dt>"Pipeline peluang"</dt><dd>"Rp786 jt"</dd></div>
              <div><dt>"Peluang Won"</dt><dd>"Rp45 jt · 1 peluang"</dd></div>
              <div><dt>"Cases aktif"</dt><dd>{move|| case_list.get().iter().filter(|c|c.status!="Selesai").count().to_string()}</dd></div>
              <div><dt>"Follow-up tepat waktu"</dt><dd>"92%"</dd></div>
              <div><dt>"Pelanggan dummy"</dt><dd>{move|| cust.get().len().to_string()}</dd></div>
            </dl>
            <div class="modal-actions wrap">
              <a class="btn dark" href="data:text/csv;charset=utf-8,Metrik,Nilai%0APipeline,Rp786%20jt%0AWon,Rp45%20jt%0AFollow-up%20tepat%20waktu,92%25%0A" download="zeecrm-report.csv">"Export CSV"</a>
              <button class="btn ghost" on:click=move|_| { modal.set(None); page.set("opportunities".into()); }>"Lihat Pipeline"</button>
            </div>
          </div>}.into_any(),
          _ => view!{<p>"Menu belum tersedia."</p>}.into_any(),
          }
        };
        view!{
        <div class="modal-backdrop" on:click=move|_| modal.set(None)>
          <div class="modal-sheet" role="dialog" on:click=move|ev| ev.stop_propagation()>
            <button class="close modal-close" aria-label="Tutup" on:click=move|_| modal.set(None)><Icon name="x"/></button>
            {content}
          </div>
        </div>}
      })}

      {move || confirm_del.get().map(|(kind,id,label)| view!{
        <div class="modal-backdrop confirm-backdrop">
          <div class="confirm-sheet" role="alertdialog" aria-label="Konfirmasi hapus">
            <h2 class="modal-title sm">"Hapus item ini?"</h2>
            <p class="hint">{label.clone()}" akan dihapus dari demo dan dicatat di Arsip."</p>
            <div class="modal-actions">
              <button class="btn ghost" on:click=move|_| confirm_del.set(None)>"Batal"</button>
              <button class="btn danger" on:click=move|_| {
                match kind.as_str() {
                  "cust" => { cust.update(|v| v.retain(|x|x.id!=id)); selected.set(None); }
                  "opp" => opp.update(|v| v.retain(|x|x.id!=id)),
                  "case" => case_list.update(|v| v.retain(|x|x.id!=id)),
                  "quote" => quote_list.update(|v| v.retain(|x|x.id!=id)),
                  "event" => event_list.update(|v| v.retain(|x|x.id!=id)),
                  "know" => know_list.update(|v| v.retain(|x|x.id!=id)),
                  _ => {}
                }
                archived.update(|v| v.push(format!("{} — dihapus (demo)", label)));
                confirm_del.set(None); modal.set(None);
                toast.set("Item dihapus dan masuk arsip".into());
              }>"Ya, Hapus"</button>
            </div>
          </div>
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
