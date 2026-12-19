//! Test của bảng tên VRM.

use super::*;

#[test]
fn du_55_ten_khong_trung_va_tra_hai_chieu() {
    let mut ds: Vec<&str> = TenVrm::TAT_CA.iter().map(|t| t.ten()).collect();
    assert_eq!(ds.len(), 55);
    for (i, t) in TenVrm::TAT_CA.iter().enumerate() {
        assert_eq!(t.chi_so(), i);
        assert_eq!(TenVrm::tu_ten(t.ten()), Some(*t));
        assert_eq!(TenVrm::tu_chi_so(i), Some(*t));
    }
    ds.sort();
    ds.dedup();
    assert_eq!(ds.len(), 55);
    assert_eq!(TenVrm::tu_ten("khong_co"), None);
    assert_eq!(TenVrm::tu_chi_so(55), None);
}

#[test]
fn thu_tu_khop_python() {
    assert_eq!(TenVrm::TAT_CA[0].ten(), "hips");
    assert_eq!(TenVrm::TAT_CA[8].ten(), "jaw");
    assert_eq!(TenVrm::TAT_CA[9].ten(), "leftShoulder");
    assert_eq!(TenVrm::TAT_CA[32].ten(), "rightShoulder");
    assert_eq!(TenVrm::TAT_CA[54].ten(), "rightLittleDistal");
}

#[test]
fn bat_buoc_15() {
    assert_eq!(TenVrm::TAT_CA.iter().filter(|t| t.bat_buoc()).count(), 15);
    assert!(!TenVrm::Chest.bat_buoc());
}

#[test]
fn doi_ben_va_ben() {
    for t in TenVrm::TAT_CA {
        assert_eq!(t.doi_ben().doi_ben(), t);
        match t.ben() {
            None => assert_eq!(t.doi_ben(), t),
            Some(b) => {
                assert_ne!(t.doi_ben().ben(), Some(b));
                let tt = t.ten();
                let dt = t.doi_ben().ten();
                let bo = |s: &str| s.trim_start_matches("left").trim_start_matches("right").to_string();
                assert_eq!(bo(tt), bo(dt));
            }
        }
    }
    assert_eq!(TenVrm::LeftEye.ben(), Some(Ben::Trai));
    assert_eq!(TenVrm::Jaw.ben(), None);
}

#[test]
fn cay_vrm() {
    assert_eq!(TenVrm::Hips.cha_chuan(), None);
    assert_eq!(TenVrm::LeftShoulder.cha_chuan(), Some(TenVrm::UpperChest));
    assert_eq!(TenVrm::RightUpperLeg.cha_chuan(), Some(TenVrm::Hips));
    assert_eq!(TenVrm::LeftIndexProximal.cha_chuan(), Some(TenVrm::LeftHand));
    assert_eq!(TenVrm::RightThumbDistal.cha_chuan(), Some(TenVrm::RightThumbProximal));
    assert_eq!(TenVrm::Jaw.cha_chuan(), Some(TenVrm::Head));
    // mọi xương đi ngược lên đều tới hips, cha cùng bên hoặc ở giữa
    for t in TenVrm::TAT_CA {
        let mut x = t;
        let mut buoc = 0;
        while let Some(c) = x.cha_chuan() {
            assert!(c.ben().is_none() || c.ben() == t.ben());
            x = c;
            buoc += 1;
            assert!(buoc < 12);
        }
        assert_eq!(x, TenVrm::Hips);
    }
}
