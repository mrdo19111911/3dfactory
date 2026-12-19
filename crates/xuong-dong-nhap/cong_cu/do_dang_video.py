"""Do dang nguoi tu video bang YOLO pose (ultralytics), chay cuc bo.

Cach goi (dung python trong _moi_truong_yolo):
  python do_dang_video.py <video> <ra.json> [--fps N] [--trong-so duong_dan.pt]

Chon MOT nguoi: khung dau lay nguoi co khung bao lon nhat, cac khung sau
bam theo nguoi co khung bao chong lap (IoU) lon nhat voi khung truoc.
Khung khong thay nguoi ghi null.
"""
import argparse
import json
import os
import sys
import time

os.environ.setdefault("YOLO_OFFLINE", "1")  # khong tu tai/gui gi them

THU_MUC = os.path.dirname(os.path.abspath(__file__))
TRONG_SO_MAC_DINH = os.path.join(THU_MUC, "_trong_so", "yolo11m-pose.pt")
TEN_DIEM = ["mui", "mat_trai", "mat_phai", "tai_trai", "tai_phai",
            "vai_trai", "vai_phai", "khuyu_trai", "khuyu_phai",
            "co_tay_trai", "co_tay_phai", "hong_trai", "hong_phai",
            "goi_trai", "goi_phai", "co_chan_trai", "co_chan_phai"]


def tinh_iou(a, b):
    """IoU hai khung bao [x1,y1,x2,y2]."""
    x1, y1 = max(a[0], b[0]), max(a[1], b[1])
    x2, y2 = min(a[2], b[2]), min(a[3], b[3])
    giao = max(0.0, x2 - x1) * max(0.0, y2 - y1)
    hop = ((a[2] - a[0]) * (a[3] - a[1]) + (b[2] - b[0]) * (b[3] - b[1]) - giao)
    return giao / hop if hop > 0 else 0.0


def chon_nguoi(hop, truoc):
    """Chon chi so nguoi: bam theo khung truoc, neu khong co thi lon nhat."""
    if not len(hop):
        return None
    dien_tich = [(h[2] - h[0]) * (h[3] - h[1]) for h in hop]
    if truoc is not None:
        iou = [tinh_iou(h, truoc) for h in hop]
        tot = max(range(len(hop)), key=lambda i: iou[i])
        if iou[tot] > 0.1:
            return tot
    return max(range(len(hop)), key=lambda i: dien_tich[i])


def do_dang(duong_video, ra_json, fps_muon, duong_trong_so):
    import cv2
    from ultralytics import YOLO
    cap = cv2.VideoCapture(duong_video)
    if not cap.isOpened():
        sys.exit("Khong mo duoc video: " + duong_video)
    fps_goc = cap.get(cv2.CAP_PROP_FPS) or 30.0
    rong = int(cap.get(cv2.CAP_PROP_FRAME_WIDTH))
    cao = int(cap.get(cv2.CAP_PROP_FRAME_HEIGHT))
    buoc = max(1, round(fps_goc / fps_muon)) if fps_muon else 1
    fps_ra = fps_goc / buoc
    mo_hinh = YOLO(duong_trong_so)
    khung, truoc, so, bat_dau = [], None, 0, time.time()
    while True:
        ok, anh = cap.read()
        if not ok:
            break
        if so % buoc == 0:
            kq = mo_hinh.predict(anh, verbose=False)[0]
            hop = kq.boxes.xyxy.cpu().numpy() if kq.boxes is not None else []
            i = chon_nguoi(hop, truoc)
            if i is None:
                khung.append({"t": round(so / fps_goc, 4), "diem": None})
            else:
                truoc = hop[i]
                xy = kq.keypoints.xy[i].cpu().numpy()
                tc = kq.keypoints.conf[i].cpu().numpy()
                diem = [[round(float(xy[k][0]), 2), round(float(xy[k][1]), 2),
                         round(float(tc[k]), 3)] for k in range(17)]
                khung.append({"t": round(so / fps_goc, 4), "diem": diem})
        so += 1
    cap.release()
    giay = time.time() - bat_dau
    with open(ra_json, "w", encoding="utf-8") as f:
        json.dump({"fps": fps_ra, "rong": rong, "cao": cao,
                   "ten_diem": TEN_DIEM, "khung": khung}, f)
    print("Xong %d khung dung, %.1f giay, %.1f khung/giay" %
          (len(khung), giay, len(khung) / max(giay, 1e-6)))


def main():
    p = argparse.ArgumentParser()
    p.add_argument("video")
    p.add_argument("ra")
    p.add_argument("--fps", type=float, default=0)
    p.add_argument("--trong-so", default=TRONG_SO_MAC_DINH)
    a = p.parse_args()
    do_dang(a.video, a.ra, a.fps, a.trong_so)


if __name__ == "__main__":
    main()
