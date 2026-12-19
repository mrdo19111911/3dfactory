//! Tác giả: chỉ Space TRẦN mới bật Phát/Dừng; Ctrl/Alt/Shift/Cmd + Space không (GD-3.5).
mod chung;
use chung::*;
use egui::{Event, Key, Modifiers};
use xuong_bang::kieu::*;
use xuong_bang::{dong_thoi_gian::BangDongThoiGian, gia};

fn space_voi(m: Modifiers) -> Vec<Vec<Event>> {
    let k = |nhan| Event::Key { key: Key::Space, physical_key: None, pressed: nhan, repeat: false, modifiers: m };
    vec![vec![k(true)], vec![k(false)]]
}

#[test]
fn chi_space_tran_bat_phat_dung() {
    let xem = gia::dong_thoi_gian();
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = BangDongThoiGian::default();
    p.khung(&mut b, &xem, vec![]);
    let co_mod = [Modifiers::CTRL, Modifiers::ALT, Modifiers::SHIFT, Modifiers::COMMAND, Modifiers::CTRL | Modifiers::SHIFT];
    for m in co_mod {
        let l = p.nhieu(&mut b, &xem, space_voi(m));
        assert!(l.is_empty(), "{m:?}+Space không được phát lệnh: {l:?}");
    }
    let l = p.nhieu(&mut b, &xem, space_voi(Modifiers::NONE));
    assert_eq!(l, vec![Lenh::Phat(!xem.dang_phat)]);
}
