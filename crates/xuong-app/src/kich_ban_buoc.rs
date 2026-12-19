//! Bộ thông dịch kịch bản dùng chung cho hai đường: cửa sổ ẩn (`kich_ban.rs`, `NgoaiMan`) và cửa sổ thật ngoài
//! màn hình (`kich_ban_cua_so.rs`). Mỗi đường chỉ cần cài `May`: chạy MỘT khung với sự kiện egui giả, đọc cây
//! AccessKit của khung gần nhất, trạng thái app, chụp ảnh.
use crate::kich_ban::{co_man, doc_dong, Buoc};
use crate::kich_ban_ve::{tim, Nut};
use egui::{accesskit::Role, Event, Modifiers, PointerButton, Pos2, Rect};
use std::path::Path;
use std::time::{Duration, Instant};

/// Một "máy" chạy kịch bản.
pub trait May {
    /// Chạy một khung với sự kiện `sk` (đi vào `egui::RawInput`).
    fn khung(&mut self, sk: Vec<Event>);
    /// Các ô trên cây AccessKit của khung gần nhất.
    fn nut(&self) -> &[Nut];
    /// Dòng trạng thái của app ("Sẵn sàng…" khi rảnh).
    fn trang_thai(&self) -> String;
    /// Ghi `tep` PNG (đường đã ghép thư mục kịch bản).
    fn chup(&mut self, tep: &Path) -> Result<(), String>;
    /// Thông tin thêm in sau `cho` (vd giờ clip); rỗng = không in.
    fn ghi_chu(&self) -> String {
        String::new()
    }
}

/// Chạy các khung, mỗi phần tử = sự kiện của một khung, rồi 2 khung rỗng (app xử lý + cây mới).
fn chuoi(m: &mut impl May, cac: Vec<Vec<Event>>) {
    for sk in cac.into_iter().chain([vec![Event::PointerGone], vec![]]) {
        m.khung(sk);
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn tim_nut(m: &impl May, chu: &str, hop: impl Fn(&Nut) -> bool) -> Result<Nut, String> {
    let man = Rect::from_min_max(Pos2::ZERO, Pos2::new(co_man().0, co_man().1));
    tim(m.nut(), chu, man, &hop).cloned().ok_or_else(|| {
        let co: Vec<&str> = m.nut().iter().filter(|n| hop(n) && man.contains(n.o.center()) && !n.chu.is_empty()).map(|n| n.chu.as_str()).take(40).collect();
        format!("không thấy {chu:?} trên màn hình; đang có: {co:?}")
    })
}

/// Bấm chuột trái tại `p`: di tới, nhấn, nhả (ba khung).
fn bam_tai(m: &mut impl May, p: Pos2) {
    let nut = |nhan| vec![Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: nhan, modifiers: Modifiers::NONE }];
    chuoi(m, vec![vec![Event::PointerMoved(p)], nut(true), nut(false)]);
}

/// Chạy khung tới khi `xong` (sau mỗi khung) hoặc hết `giay`.
fn chay_trong(m: &mut impl May, giay: f32, mut xong: impl FnMut(&dyn Fn() -> String) -> bool) {
    let het = Instant::now() + Duration::from_secs_f32(giay.max(0.0));
    while Instant::now() < het {
        m.khung(vec![]);
        if xong(&|| m.trang_thai()) {
            return;
        }
        std::thread::sleep(Duration::from_millis(15));
    }
}

/// Chạy một lệnh; Err = lỗi kịch bản (dòng sau vẫn chạy). `Ok(false)` = thoát.
pub fn buoc(m: &mut impl May, b: &Buoc, thu_muc: &Path) -> Result<bool, String> {
    match b {
        Buoc::Bam(chu) => {
            let n = tim_nut(m, chu, |n| n.bam_duoc)?;
            bam_tai(m, n.o.center());
        }
        Buoc::BamTai(x, y) => bam_tai(m, Pos2::new(*x, *y)),
        Buoc::Keo(ten, v) => {
            let n = tim_nut(m, ten, |n| n.vai == Role::Slider)?;
            let (_, min, max) = n.so.ok_or("thanh không có khoảng giá trị")?;
            if !(min..=max).contains(v) {
                return Err(format!("giá trị {v} ngoài khoảng [{min}, {max}]"));
            }
            let x = n.o.min.x + ((v - min) / (max - min).max(1e-9)) as f32 * n.o.width();
            bam_tai(m, Pos2::new(x, n.o.center().y));
        }
        Buoc::Go(chu) => {
            let n = tim_nut(m, "", |n| matches!(n.vai, Role::TextInput | Role::SearchInput))?;
            bam_tai(m, n.o.center());
            chuoi(m, vec![vec![Event::Text(chu.clone())]]);
        }
        Buoc::Cuon(d) => {
            // rê chuột vào cột trái (bảng cuộn), cuộn `d` điểm (dương = xuống), chạy thêm khung cho cuộn mượt xong
            let sk = |e| vec![e];
            let vao = Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0, -*d), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Unknown, modifiers: Modifiers::NONE };
            chuoi(m, vec![sk(Event::PointerMoved(Pos2::new(150.0, 400.0))), sk(vao)]);
            chay_trong(m, 0.4, |_| false);
        }
        Buoc::Cho(giay) => {
            let truoc = m.ghi_chu();
            let mut n = 0;
            chay_trong(m, *giay, |_| {
                n += 1;
                false
            });
            eprintln!("kich_ban: cho {giay} s = {n} khung ({:.1} khung/s)", n as f32 / giay.max(1e-3));
            if !truoc.is_empty() {
                eprintln!("kich_ban:   trước: {truoc} | sau: {}", m.ghi_chu());
            }
        }
        Buoc::ChoXong(giay) => {
            let mut lien = 0;
            chay_trong(m, *giay, |tt| {
                lien = if tt().starts_with("Sẵn sàng") { lien + 1 } else { 0 };
                lien >= 5
            });
            if lien < 5 {
                return Err(format!("quá {giay} s chưa xong: {}", m.trang_thai()));
            }
        }
        Buoc::Chup(tep) => m.chup(&thu_muc.join(tep))?,
        Buoc::Thoat => return Ok(false),
    }
    Ok(true)
}

/// Chạy cả `van_ban` trên máy `m` (đường tương đối tính từ `thu_muc`), giờ in tính từ `dau`. Trả số dòng lỗi.
pub fn chay_dong(m: &mut impl May, van_ban: &str, thu_muc: &Path, dau: Instant) -> usize {
    let mut loi = 0;
    for (i, dong) in van_ban.lines().enumerate().map(|(i, d)| (i + 1, d.trim())) {
        if dong.is_empty() || dong.starts_with('#') {
            continue;
        }
        let kq = doc_dong(dong).and_then(|b| buoc(m, &b, thu_muc));
        let t = dau.elapsed().as_secs_f32();
        match kq {
            Ok(tiep) => {
                eprintln!("kich_ban: OK dòng {i} ({t:.1} s): {dong}");
                if !tiep {
                    break;
                }
            }
            Err(e) => {
                loi += 1;
                eprintln!("kich_ban: LOI dòng {i} ({t:.1} s): {dong} — {e}");
            }
        }
    }
    loi
}
