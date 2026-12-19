//! BVH giả viết tay (DONG-0.3): 7 file hợp lệ (3 và 6 kênh, End Site, ZXY/YXZ, CRLF, tab, gốc chỉ 3 kênh)
//! và 5 file hỏng kèm SỐ DÒNG lỗi mong đợi (đếm từ 1 = dòng của token sai đầu tiên). Đơn vị offset: cm.

/// BVH nhỏ nhất: ROOT 6 kênh (ZXY) + 1 JOINT 3 kênh + End Site, 2 khung.
pub const BVH_NHO: &str = "HIERARCHY
ROOT Hips
{
  OFFSET 0 90 0
  CHANNELS 6 Xposition Yposition Zposition Zrotation Xrotation Yrotation
  JOINT Spine
  {
    OFFSET 0 10 0
    CHANNELS 3 Zrotation Xrotation Yrotation
    End Site
    {
      OFFSET 0 10 0
    }
  }
}
MOTION
Frames: 2
Frame Time: 0.0333333
0 90 0 0 0 0 0 0 0
0 90 0 0 10 0 5 0 0
";

/// Thứ tự YXZ, chuỗi 2 khớp + End Site, 3 khung (khớp giữa xoay 90° quanh Y ở khung 2).
pub const BVH_YXZ: &str = "HIERARCHY
ROOT Hips
{
  OFFSET 0 95 0
  CHANNELS 6 Xposition Yposition Zposition Yrotation Xrotation Zrotation
  JOINT Spine
  {
    OFFSET 0 12 0
    CHANNELS 3 Yrotation Xrotation Zrotation
    JOINT Head
    {
      OFFSET 0 30 2
      CHANNELS 3 Yrotation Xrotation Zrotation
      End Site
      {
        OFFSET 0 15 0
      }
    }
  }
}
MOTION
Frames: 3
Frame Time: 0.04
0 95 0 0 0 0 0 0 0 0 0 0
1 95 0 90 0 0 0 0 0 0 0 0
2 95 0 0 0 0 90 0 0 0 30 0
";

/// Mọi khớp đều 6 kênh (khớp con có kênh vị trí riêng), 2 khung.
pub const BVH_6KENH_MOI_KHOP: &str = "HIERARCHY
ROOT Hips
{
  OFFSET 0 90 0
  CHANNELS 6 Xposition Yposition Zposition Zrotation Xrotation Yrotation
  JOINT Spine
  {
    OFFSET 0 10 0
    CHANNELS 6 Xposition Yposition Zposition Zrotation Xrotation Yrotation
    End Site
    {
      OFFSET 0 10 0
    }
  }
}
MOTION
Frames: 2
Frame Time: 0.0333333
0 90 0 0 0 0 0 10 0 0 0 0
5 90 0 0 0 0 0 11 0 20 0 0
";

/// Thụt lề và ngăn số bằng TAB, 2 khung.
pub const BVH_TAB: &str = "HIERARCHY\nROOT\tHips\n{\n\tOFFSET\t0\t90\t0\n\tCHANNELS\t6\tXposition\tYposition\tZposition\tZrotation\tXrotation\tYrotation\n\tJOINT\tSpine\n\t{\n\t\tOFFSET\t0\t10\t0\n\t\tCHANNELS\t3\tZrotation\tXrotation\tYrotation\n\t\tEnd Site\n\t\t{\n\t\t\tOFFSET\t0\t10\t0\n\t\t}\n\t}\n}\nMOTION\nFrames:\t2\nFrame Time:\t0.0333333\n0\t90\t0\t0\t0\t0\t0\t0\t0\n0\t90\t0\t0\t10\t0\t5\t0\t0\n";

/// Gốc CHỈ 3 kênh xoay (không kênh vị trí), 2 khung.
pub const BVH_GOC_3KENH: &str = "HIERARCHY
ROOT Hips
{
  OFFSET 0 90 0
  CHANNELS 3 Zrotation Xrotation Yrotation
  JOINT Spine
  {
    OFFSET 0 10 0
    CHANNELS 3 Zrotation Xrotation Yrotation
    End Site
    {
      OFFSET 0 10 0
    }
  }
}
MOTION
Frames: 2
Frame Time: 0.0333333
0 0 0 0 0 0
0 15 0 0 0 0
";

/// Hai chân kiểu tên Mixamo (LeftUpLeg/LeftLeg/LeftFoot/LeftToeBase) + Spine/Head, 2 khung (để thử bảng tên).
pub const BVH_CHAN: &str = "HIERARCHY
ROOT Hips
{
  OFFSET 0 93 0
  CHANNELS 6 Xposition Yposition Zposition Zrotation Xrotation Yrotation
  JOINT LeftUpLeg
  {
    OFFSET 9 -3 0
    CHANNELS 3 Zrotation Xrotation Yrotation
    JOINT LeftLeg
    {
      OFFSET 1 -41 0
      CHANNELS 3 Zrotation Xrotation Yrotation
      JOINT LeftFoot
      {
        OFFSET 0 -41 -1
        CHANNELS 3 Zrotation Xrotation Yrotation
        JOINT LeftToeBase
        {
          OFFSET 0 -6 12
          CHANNELS 3 Zrotation Xrotation Yrotation
          End Site
          {
            OFFSET 0 0 7
          }
        }
      }
    }
  }
  JOINT RightUpLeg
  {
    OFFSET -9 -3 0
    CHANNELS 3 Zrotation Xrotation Yrotation
    JOINT RightLeg
    {
      OFFSET -1 -41 0
      CHANNELS 3 Zrotation Xrotation Yrotation
      JOINT RightFoot
      {
        OFFSET 0 -41 -1
        CHANNELS 3 Zrotation Xrotation Yrotation
        JOINT RightToeBase
        {
          OFFSET 0 -6 12
          CHANNELS 3 Zrotation Xrotation Yrotation
          End Site
          {
            OFFSET 0 0 7
          }
        }
      }
    }
  }
  JOINT Spine
  {
    OFFSET 0 10 0
    CHANNELS 3 Zrotation Xrotation Yrotation
    JOINT Head
    {
      OFFSET 0 50 0
      CHANNELS 3 Zrotation Xrotation Yrotation
      End Site
      {
        OFFSET 0 16 0
      }
    }
  }
}
MOTION
Frames: 2
Frame Time: 0.0333333
0 93 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0
0 93 2 0 0 0 0 -20 0 0 30 0 0 -10 0 0 0 0 0 20 0 0 0 0 0 0 0 0 0 0 0 0 0 0 5 0
";

/// `BVH_NHO` với xuống dòng CRLF.
pub fn bvh_crlf() -> String {
    BVH_NHO.replace('\n', "\r\n")
}

/// Mọi BVH hợp lệ: (tên, nội dung).
pub fn bvh_hop_le() -> Vec<(&'static str, String)> {
    let mut v: Vec<(&'static str, String)> = [
        ("nho", BVH_NHO),
        ("yxz", BVH_YXZ),
        ("6kenh_moi_khop", BVH_6KENH_MOI_KHOP),
        ("tab", BVH_TAB),
        ("goc_3kenh", BVH_GOC_3KENH),
        ("chan", BVH_CHAN),
    ]
    .into_iter()
    .map(|(t, s)| (t, s.to_string()))
    .collect();
    v.push(("crlf", bvh_crlf()));
    v
}

/// BVH hỏng (thiếu `}`: dòng 6 gặp `MOTION` khi khối ROOT chưa đóng).
pub const BVH_HONG: &str = "HIERARCHY
ROOT Hips
{
  OFFSET 0 90 0
  CHANNELS 6 Xposition Yposition Zposition Zrotation Xrotation Yrotation
MOTION
Frames: 1
";

/// BVH hỏng kèm dòng lỗi mong đợi: (tên, nội dung, dòng). Các file 2–5 là `BVH_NHO` sửa đúng một dòng.
pub const BVH_HONG_DS: [(&str, &str, usize); 5] = [
    ("thieu_ngoac", BVH_HONG, 6),
    ("so_hong", "HIERARCHY\nROOT Hips\n{\n  OFFSET 0 90 0\n  CHANNELS 6 Xposition Yposition Zposition Zrotation Xrotation Yrotation\n  JOINT Spine\n  {\n    OFFSET 0 10 0\n    CHANNELS 3 Zrotation Xrotation Yrotation\n    End Site\n    {\n      OFFSET 0 10 0\n    }\n  }\n}\nMOTION\nFrames: 2\nFrame Time: 0.0333333\n0 90 0 0 0 0 0 0 0\n0 90 0 0 abc 0 5 0 0\n", 20),
    ("thieu_gia_tri", "HIERARCHY\nROOT Hips\n{\n  OFFSET 0 90 0\n  CHANNELS 6 Xposition Yposition Zposition Zrotation Xrotation Yrotation\n  JOINT Spine\n  {\n    OFFSET 0 10 0\n    CHANNELS 3 Zrotation Xrotation Yrotation\n    End Site\n    {\n      OFFSET 0 10 0\n    }\n  }\n}\nMOTION\nFrames: 2\nFrame Time: 0.0333333\n0 90 0 0 0 0 0 0\n0 90 0 0 10 0 5 0 0\n", 19),
    ("thieu_ten_kenh", "HIERARCHY\nROOT Hips\n{\n  OFFSET 0 90 0\n  CHANNELS 6 Xposition Yposition Zposition Zrotation Xrotation Yrotation\n  JOINT Spine\n  {\n    OFFSET 0 10 0\n    CHANNELS 3 Zrotation Xrotation\n    End Site\n    {\n      OFFSET 0 10 0\n    }\n  }\n}\nMOTION\nFrames: 2\nFrame Time: 0.0333333\n0 90 0 0 0 0 0 0 0\n0 90 0 0 10 0 5 0 0\n", 9),
    ("kenh_la", "HIERARCHY\nROOT Hips\n{\n  OFFSET 0 90 0\n  CHANNELS 6 Xposition Yposition Zposition Zrotation Xrotation Yrotation\n  JOINT Spine\n  {\n    OFFSET 0 10 0\n    CHANNELS 3 Zrotation Xrotation Wrotation\n    End Site\n    {\n      OFFSET 0 10 0\n    }\n  }\n}\nMOTION\nFrames: 2\nFrame Time: 0.0333333\n0 90 0 0 0 0 0 0 0\n0 90 0 0 10 0 5 0 0\n", 9),
];
