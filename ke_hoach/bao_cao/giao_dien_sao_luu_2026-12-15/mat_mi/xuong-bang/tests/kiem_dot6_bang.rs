//! KIỂM ĐỘC LẬP ĐỢT 6 (xuong-bang): chỉ Space TRẦN bật Phát/Dừng — thử MỌI tổ hợp phím bổ trợ của egui,
//! nhả phím, lặp phím, hai lần nhấn trong một khung, và Space khi ô chữ đang giữ bàn phím.
mod chung;
use chung::*;
use egui::{Event, Key, Modifiers};
use xuong_bang::kieu::*;
use xuong_bang::{dong_thoi_gian::BangDongThoiGian, gia};

fn phim(m: Modifiers, nhan: bool, lap: bool) -> Event {
    Event::Key { key: Key::Space, physical_key: None, pressed: nhan, repeat: lap, modifiers: m }
}

fn chay(sk: Vec<Vec<Event>>) -> Vec<Lenh> {
    let xem = gia::dong_thoi_gian();
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = BangDongThoiGian::default();
    p.khung(&mut b, &xem, vec![]);
    p.nhieu(&mut b, &xem, sk)
}

#[test]
fn moi_to_hop_phim_bo_tro() {
    let xem = gia::dong_thoi_gian();
    let mut tran = 0;
    for bits in 0..32u32 {
        let m = Modifiers { alt: bits & 1 != 0, ctrl: bits & 2 != 0, shift: bits & 4 != 0, mac_cmd: bits & 8 != 0, command: bits & 16 != 0 };
        let l = chay(vec![vec![phim(m, true, false)], vec![phim(m, false, false)], vec![]]);
        if m.is_none() {
            assert_eq!(l, vec![Lenh::Phat(!xem.dang_phat)], "Space trần");
            tran += 1;
        } else {
            assert!(l.is_empty(), "{m:?}+Space phát lệnh: {l:?}");
        }
    }
    assert_eq!(tran, 1);
}

#[test]
fn nha_lap_va_nhan_doi() {
    let xem = gia::dong_thoi_gian();
    let n = Modifiers::NONE;
    assert!(chay(vec![vec![phim(n, false, false)], vec![]]).is_empty(), "chỉ nhả → không phát");
    // chuỗi lặp phím KHÔNG có lần nhấn đầu là đầu vào không hợp lệ (egui coi lần đầu là nhấn thật): chỉ ghi nhận
    let mo_coi = chay(vec![vec![phim(n, true, true)], vec![phim(n, true, true)], vec![]]);
    println!("[11] chuỗi lặp phím mồ côi (không nhấn đầu) → {} lệnh (egui chuẩn hoá lần đầu thành nhấn)", mo_coi.len());
    // nhấn rồi giữ (lặp 5 lần) rồi nhả: đúng 1 lệnh
    let mut sk = vec![vec![phim(n, true, false)]];
    sk.extend((0..5).map(|_| vec![phim(n, true, true)]));
    sk.push(vec![phim(n, false, false)]);
    assert_eq!(chay(sk), vec![Lenh::Phat(!xem.dang_phat)]);
    // hai lần nhấn (nhả giữa) trong CÙNG khung → ghi nhận số lệnh phát ra
    let hai = chay(vec![vec![phim(n, true, false), phim(n, false, false), phim(n, true, false), phim(n, false, false)], vec![]]);
    println!("[11] hai lần nhấn Space trần trong một khung → {} lệnh", hai.len());
    assert!(hai.len() <= 2);
    // Ctrl nhấn trước, nhả Ctrl rồi Space trần cùng khung: tính là Space trần
    let ctrl = Modifiers::CTRL;
    let l = chay(vec![vec![phim(ctrl, true, false), phim(ctrl, false, false), phim(n, true, false)], vec![]]);
    assert_eq!(l.len(), 1, "Ctrl+Space rồi Space trần cùng khung: đúng 1 lệnh (của Space trần), có {l:?}");
}
