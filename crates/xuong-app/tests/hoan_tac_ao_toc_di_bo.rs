//! Kịch bản ẩn: mặc áo → chọn tóc → chọn clip đi bộ → Phat(true) rồi Hoàn tác 3 lần.
//! `Phat` không vào lịch sử; `ChonClip` thì có (clip nằm trong DuAn) → 3 bước: lần 1 bỏ đi bộ, lần 2 bỏ tóc, lần 3 bỏ áo.
use xuong_app::kieu::*;
use xuong_app::lich_su::LichSu;

#[test]
fn hoan_tac_lan_2_bo_toc_lan_3_bo_ao() {
    let (mut d, mut ls) = (DuAn::default(), LichSu::moi());
    for l in [
        Lenh::MacDo { id: "ao".into(), mac: true },
        Lenh::ChonToc { cu: None, moi: Some("toc".into()) },
        Lenh::ChonClip { cu: None, moi: Some("di_bo".into()) },
        Lenh::Phat(true),
    ] {
        ls.thuc_hien(&mut d, &l);
    }
    assert_eq!(ls.so_buoc_lui(), 3, "Phat không là bước; áo, tóc, clip là 3 bước");
    assert!(ls.hoan_tac(&mut d));
    println!("sau lần 1: clip={:?} toc={:?} ao={}", d.clip, d.toc, d.do_mac.contains("ao"));
    assert_eq!((d.clip.as_deref(), d.toc.as_deref(), d.do_mac.contains("ao")), (None, Some("toc"), true));
    assert!(ls.hoan_tac(&mut d));
    println!("sau lần 2: clip={:?} toc={:?} ao={}", d.clip, d.toc, d.do_mac.contains("ao"));
    assert_eq!((d.toc.as_deref(), d.do_mac.contains("ao")), (None, true), "lần 2 bỏ tóc, còn áo");
    assert!(ls.hoan_tac(&mut d));
    println!("sau lần 3: clip={:?} toc={:?} ao={}", d.clip, d.toc, d.do_mac.contains("ao"));
    assert_eq!((d.toc.as_deref(), d.do_mac.contains("ao")), (None, false), "lần 3 bỏ áo");
    assert!(!ls.hoan_tac(&mut d), "hết bước");
}
