//! JSON viết tay của mẫu VRM 1.0 ĐÚNG tối thiểu (XUAT-4.1): 15 xương humanoid bắt buộc ở tư thế T nhìn +Z
//! (trái nhân vật ở +X), 1 lưới có da (khớp hips + head), meta đủ, 1 biểu cảm "happy",
//! 1 chuỗi lò xo (2 nút tóc dưới head) + 1 collider cầu ở head. Khớp với bố cục byte của `gia_bin`.

use crate::gia_bin::*;
use serde_json::{json, Value};

/// (tên nút, dịch cục bộ, con). Chỉ số nút = vị trí trong bảng. Không xoay → tư thế T là tư thế nghỉ.
const NUT: [(&str, [f32; 3], &[u32]); 18] = [
    ("hips", [0.0, 1.0, 0.0], &[1, 9, 12]),
    ("spine", [0.0, 0.2, 0.0], &[2, 3, 6]),
    ("head", [0.0, 0.4, 0.0], &[16]),
    ("leftUpperArm", [0.2, 0.3, 0.0], &[4]),
    ("leftLowerArm", [0.3, 0.0, 0.0], &[5]),
    ("leftHand", [0.25, 0.0, 0.0], &[]),
    ("rightUpperArm", [-0.2, 0.3, 0.0], &[7]),
    ("rightLowerArm", [-0.3, 0.0, 0.0], &[8]),
    ("rightHand", [-0.25, 0.0, 0.0], &[]),
    ("leftUpperLeg", [0.1, -0.05, 0.0], &[10]),
    ("leftLowerLeg", [0.0, -0.45, 0.0], &[11]),
    ("leftFoot", [0.0, -0.45, 0.0], &[]),
    ("rightUpperLeg", [-0.1, -0.05, 0.0], &[13]),
    ("rightLowerLeg", [0.0, -0.45, 0.0], &[14]),
    ("rightFoot", [0.0, -0.45, 0.0], &[]),
    ("than", [0.0, 0.0, 0.0], &[]),
    ("toc_1", [0.0, 0.1, -0.1], &[17]),
    ("toc_2", [0.0, -0.1, 0.0], &[]),
];

/// Nút mang lưới có da.
pub const NUT_LUOI: usize = 15;
/// Hai nút của chuỗi lò xo tóc.
pub const NUT_TOC: [usize; 2] = [16, 17];

fn cac_nut() -> Value {
    let v: Vec<Value> = NUT.iter().enumerate().map(|(i, (ten, t, con))| {
        let mut n = json!({ "name": ten });
        if i == NUT_LUOI {
            n["mesh"] = json!(0);
            n["skin"] = json!(0);
        } else {
            n["translation"] = json!(t);
        }
        if !con.is_empty() { n["children"] = json!(con); }
        n
    }).collect();
    Value::Array(v)
}

fn phan_luoi() -> Value {
    let view = |o: usize, d: usize, t: Option<u32>| match t {
        Some(t) => json!({"buffer": 0, "byteOffset": o, "byteLength": d, "target": t}),
        None => json!({"buffer": 0, "byteOffset": o, "byteLength": d}),
    };
    json!({
        "buffers": [{ "byteLength": DAI_BIN }],
        "bufferViews": [
            view(VT_VI_TRI, 36, Some(34962)), view(VT_KHOP, 12, Some(34962)), view(VT_TRONG_SO, 48, Some(34962)),
            view(VT_HINH, 36, Some(34962)), view(VT_IBM, 128, None), view(VT_CHI_SO, 6, Some(34963)),
        ],
        "accessors": [
            {"bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3", "min": [-0.1, 1.2, 0.0], "max": [0.1, 1.4, 0.0]},
            {"bufferView": 1, "componentType": 5121, "count": 3, "type": "VEC4"},
            {"bufferView": 2, "componentType": 5126, "count": 3, "type": "VEC4"},
            {"bufferView": 3, "componentType": 5126, "count": 3, "type": "VEC3", "min": HINH, "max": HINH},
            {"bufferView": 4, "componentType": 5126, "count": 2, "type": "MAT4"},
            {"bufferView": 5, "componentType": 5123, "count": 3, "type": "SCALAR"},
        ],
        "meshes": [{
            "name": "than",
            "primitives": [{ "attributes": {"POSITION": 0, "JOINTS_0": 1, "WEIGHTS_0": 2},
                             "indices": 5, "mode": 4, "targets": [{"POSITION": 3}] }],
            "weights": [0.0],
            "extras": { "targetNames": ["vui"] },
        }],
        "skins": [{ "joints": [0, 2], "inverseBindMatrices": 4, "skeleton": 0 }],
    })
}

fn vrmc_vrm() -> Value {
    let xuong: serde_json::Map<String, Value> = NUT.iter().take(15).enumerate()
        .map(|(i, (ten, _, _))| (ten.to_string(), json!({ "node": i }))).collect();
    json!({
        "specVersion": "1.0",
        "meta": {
            "name": "mau_dung", "version": "1", "authors": ["xuong-kiem-vrm"],
            "licenseUrl": "https://vrm.dev/licenses/1.0/",
            "avatarPermission": "onlyAuthor", "commercialUsage": "personalNonProfit",
            "creditNotation": "required", "modification": "prohibited", "allowRedistribution": false,
            "allowExcessivelyViolentUsage": false, "allowExcessivelySexualUsage": false,
            "allowPoliticalOrReligiousUsage": false, "allowAntisocialOrHateUsage": false,
        },
        "humanoid": { "humanBones": xuong },
        "expressions": {
            "preset": { "happy": {
                "morphTargetBinds": [{ "node": NUT_LUOI, "index": 0, "weight": 1.0 }],
                "isBinary": false, "overrideBlink": "none", "overrideLookAt": "none", "overrideMouth": "none",
            }},
            "custom": {},
        },
    })
}

fn vrmc_lo_xo() -> Value {
    let khop = |n: usize| json!({ "node": n, "hitRadius": 0.02, "stiffness": 1.0, "gravityPower": 0.0,
                                   "gravityDir": [0.0, -1.0, 0.0], "dragForce": 0.4 });
    json!({
        "specVersion": "1.0",
        "colliders": [{ "node": 2, "shape": { "sphere": { "offset": [0.0, 0.0, 0.0], "radius": 0.1 } } }],
        "colliderGroups": [{ "name": "dau", "colliders": [0] }],
        "springs": [{ "name": "toc", "joints": [khop(NUT_TOC[0]), khop(NUT_TOC[1])], "colliderGroups": [0] }],
    })
}

/// JSON đầy đủ của mẫu đúng.
pub fn json_dung() -> Value {
    let mut g = phan_luoi();
    g["asset"] = json!({ "version": "2.0", "generator": "xuong-kiem-vrm gia (viết tay)" });
    g["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_springBone"]);
    g["scene"] = json!(0);
    g["scenes"] = json!([{ "nodes": [0, NUT_LUOI] }]);
    g["nodes"] = cac_nut();
    g["extensions"] = json!({ "VRMC_vrm": vrmc_vrm(), "VRMC_springBone": vrmc_lo_xo() });
    g
}
