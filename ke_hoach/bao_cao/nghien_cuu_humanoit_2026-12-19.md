# Nghiên cứu repo Humanoit (azakhary/humanoit), ngày 2026-12-19

## Tóm tắt (đọc phần này là đủ)

1. **Humanoit là gì:** một trang web dựng nhân vật 3D. Người dùng kéo thanh để đổi dáng và mặt, chải tóc từng lọn, may áo từ rập giấy, rồi xuất tệp cho game. Một người viết trong khoảng 5 ngày, có AI giúp rất nhiều; mới công bố và đang rất nổi.
2. **Điều quan trọng nhất:** thân và mặt "xịn" của nó là nhân vật MetaHuman của hãng Epic. Repo không chứa tệp Epic, nhưng lúc chạy nó tải từ máy chủ Epic theo điều khoản của Epic. Ta cấm Epic, nên chỉ học *cách làm* rồi tự viết lại, không chép con số hay dữ liệu nào của phần đó.
3. **Nhân vật thứ hai:** có một nhân vật của Meta, dùng tự do nếu ghi công, nhưng bị cắt bớt (không xương mặt, không xuất cho game).
4. **Kết quả kiểm tra:** không thấy MB-Lab, mã độc hay mật khẩu ghi sẵn; không thấy nội dung học sinh hay trẻ em. Riêng mẫu "Anime" (đầu to, vai hẹp, váy caro) thì ta không nên lấy làm gốc.
5. **Rủi ro nếu dùng chính nó** (ta không dùng): phải dán lệnh cài vào cửa sổ dòng lệnh, và phần chạy trên máy tự cập nhật từ trang của tác giả, tức là phải tin tác giả tuyệt đối.
6. **Đáng học nhất – tóc:** khi đổi dáng, chỉ khoảng 3/10 đoạn đầu sợi (gần chân tóc) bám theo da đầu, phần buông giữ nguyên. Khi đang kéo thanh thì chưa khớp lại, thả tay mới khớp. Ví dụ: kéo "đầu to" thì tóc trượt theo ngay, không khựng; hiện app ta mất gần nửa giây mỗi lần.
7. **Đáng học – áo:** đồ bó (tất, găng) được "cắt" thẳng từ da nên không bao giờ xuyên. Áo thường thì đẩy từng điểm vải ra khỏi da một chút, rồi chấm điểm trước khi nhận: còn xuyên quá mức là bỏ.
8. **Đáng học – thân và da:** gõ số đo (ngực, eo, mông, cao) thì máy tự tìm vị trí thanh. Có bảng số đo phụ nữ thật 19–26 tuổi, dùng làm dáng mặc định và nút "ngẫu nhiên". Màu da tính từ sắc tố và máu nên luôn ra màu da người thật. Có một bộ ảnh da được dùng tự do; tôi đã tải sẵn về để ta thử.
9. **Đáng học – xuất tệp:** bảng đổi tên xương sang chuẩn chung (giúp làm VRM), cách gom mỗi điểm da về 4 xương mà ít sai nhất, kho tư thế dạng tệp chữ, chuyển động "đứng thở" tự sinh.
10. **Không nên bắt chước:** kiểu "trang web + chương trình phụ", bộ mô phỏng vải giấy phép GPL viết bằng Python, và cách cắt từng món đồ bằng hàng nghìn con số đo tay. Nó cũng không xuất được VRM.
11. **Độ tin cậy:** phần lớn kết luận đọc thẳng từ mã. Tôi không chạy gì, nên tốc độ và chất lượng thực tế **chưa kiểm**.

---

## Phần kỹ thuật

### 0. Cách đọc

- Đường dẫn trong báo cáo tính từ `xuong/ngoai/humanoit/tai_ve/humanoit/` (commit `29ef3b4d`).
- Nguồn tải, checksum và phần chưa tải ghi trong `xuong/ngoai/humanoit/NGUON.md`.
- Ghi chú đọc mã chi tiết (5 người đọc song song) nằm ở `xuong/ngoai/humanoit/ghi_chu_doc/`:
  - `1_nen_tang_companion.md`
  - `2_than_mat.md`
  - `3_toc.md`
  - `4_quan_ao.md`
  - `5_xuong_xuat_giao_dien.md`
- Nhãn:
  - **[ĐỌC]**: thấy trực tiếp trong mã hoặc tài liệu.
  - **[SUY]**: suy luận từ mã, chưa có bằng chứng trực tiếp.
  - **[CHƯA KIỂM]**: chưa xác minh (chủ yếu vì không chạy chương trình).
- Mục 17 liệt kê những điểm tôi đã tự mở tệp kiểm lại.
- Công việc ước lượng theo "ngày công của một người quen Rust". Đây là ước lượng của người đọc mã **[SUY]**.

### 1. Tổng quan, tác giả, mức hoạt động

- **Mục đích** [ĐỌC]:
  - "Shape, dress and animate 3D characters in your browser" (`README.md:3`).
  - Gồm ba luồng: tạo hình thân/mặt (kiểu MetaHuman Creator), chải tóc từng lọn (kiểu Ornatrix), may quần áo bằng rập và mô phỏng vải (kiểu Marvelous Designer) (`README.md:16-20`).
- **Tác giả** [ĐỌC]: Avetis Zakharyan (`AUTHORS`). Có thêm khoảng 15 commit của 8 người đóng góp.
- **Giấy phép** [ĐỌC]: MIT, nhưng chỉ phủ **mã + tài liệu + 3 ảnh da Soft Porcelain**. Mô hình, dữ liệu và tài sản khác loại trừ (`LICENSES.md:3-5`).
- **Mức hoạt động** [ĐỌC]:
  - 115 commit, tất cả trong 2026-12-15 → 12-19.
  - Commit đầu "Initial release" thêm 1.384 tệp / ~170k dòng một lần, nên lịch sử cũ đã bị cắt (`docs/packages.md:114`).
  - Có tag v1.1. Lúc tải: 3.021 sao, 448 fork, 17 issue mở.
- **Dấu hiệu AI sinh mã** [ĐỌC]:
  - trailer `Co-Authored-By: Claude …` trong log;
  - các nhánh `codex/*`;
  - `AGENTS.md` và 12 thư mục `skills/humanoit-*/SKILL.md`;
  - khoảng 278k dòng trong 5 ngày;
  - minh hoạ do AI sinh (`LICENSES.md:20`).
  - [SUY] Một người điều phối nhiều tác tử AI. Trình độ kỹ thuật cao nhưng mã chưa có "thời gian thử" ngoài đời.
- **Tên cũ** "Forma" / "UltraHuman" còn sót, ví dụ `src/main.js:34`, `services/api-keys.mjs:66`.

### 2. Công nghệ, kiến trúc, luồng dữ liệu, cách chạy

- **Công nghệ** [ĐỌC] (`package.json:37-67`, phiên bản ghim cứng):
  - JavaScript ESM, three.js 0.181 (WebGL), three-mesh-bvh, Vite 7;
  - react 19 dùng rải rác;
  - MediaPipe, meshoptimizer, fflate;
  - Node ≥ 22.12.
- **Chương trình phụ Python** do `uv` tải, wheel ghim hash (`services/managed-python.mjs:11-35`):
  - NumPy/SciPy để chuyển đổi dữ liệu nhân vật;
  - torch cho tóc-từ-ảnh;
  - NeDO + Warp cho vải.
- **Kiến trúc** [ĐỌC] (`docs/browser-and-mcp.md:5-21`):
  - **Tab trình duyệt**: toàn bộ giao diện, kết xuất và phần lớn tính toán (worker JS/WASM).
  - **Companion** (`companion/main.mjs`): tiến trình Node nghe `127.0.0.1:5868` (`main.mjs:88`), các tuyến cố định (`companion/server.mjs:6-29`). Nó tải gói, chạy Python/GPU (vải, tóc-từ-ảnh) và giữ khoá API.
  - **Cầu MCP** (`mcp/server.mjs`): cho trợ lý AI cục bộ điều khiển editor qua WebSocket loopback 5867/15867/25867, ghép bằng mã dùng một lần.
- **Luồng dữ liệu:** tab ↔ Companion (HTTP loopback, token theo origin) ↔ Python/GPU cục bộ.
  - Companion chỉ gọi Google (Gemini/"Nano Banana") hoặc Tripo khi người dùng bật và tự nhập khoá.
- **Bắt buộc có Companion** kể cả để hiện nhân vật mặc định (`README.md:26`), vì trình duyệt không có sẵn lưới thân/đầu.
- **Cách chạy theo tài liệu** (tôi KHÔNG chạy):
  1. `npm ci && npm run dev` rồi mở `localhost:5848/editor`.
  2. Bấm "Show command" để lấy lệnh cài Companion, dán vào terminal.
  3. Bấm Connect → Allow → Download (`README.md:28-38`).
- **Dự án `.humanoit`**: tệp ZIP, tài sản đặt tên theo sha256, có giới hạn dung lượng (`src/app/storage.js:549-662`).

### 3. Gói dữ liệu ngoài (Companion tải lúc chạy)

- **Cơ chế chung** [ĐỌC]:
  - Trình duyệt chỉ gửi ID gói.
  - Companion tự biết URL, chặn chuyển hướng lạ, giới hạn kích thước.
  - Tệp được ghi `.part` rồi mới đổi tên khi SHA-256 khớp với giá trị ghim trong `services/pack-files.json` (`services/package-download.mjs:6-14`).
  - Không gói nào đòi đăng nhập; một số coi việc bấm Download là chấp nhận điều khoản.
- Danh mục đầy đủ (19 mục, có URL, byte, hash) nằm trong `ghi_chu_doc/1_nen_tang_companion.md` mục 4. Tóm tắt:

| Gói | Nguồn | Giấy phép | Với ta |
|---|---|---|---|
| Dữ liệu nhân vật MetaHuman (thân, mặt, rig, DNA; 21 gói nén 145.746.981 B → 24 tệp 105 MB) | `cdn.unrealengine.com/dependencies` (`services/character-catalog.mjs:7-9`) | Unreal EULA 5.9 | **Cấm** (Epic). Không tải |
| Skin 2K (313 MB), Athletic, mô hình giọng nói | nhập tay từ thư mục riêng | Epic | **Cấm** |
| Momentum Human Rig v1.2.2 (Meta) | tự đóng gói lại từ `github.com/facebookresearch/MHR` (`services/package-catalog.mjs:15-16`) | Apache-2.0 (`public/body/NOTICE.txt`) | Sạch. Không tải (repo không cấp tệp; muốn dùng thì người dùng quyết) |
| MediaPipe face / pose landmarker | `storage.googleapis.com` | Apache-2.0 | Sạch, chưa cần |
| BodyParts3D (giải phẫu mặt) | `dbarchive.biosciencedbc.jp` | CC BY 4.0 | Sạch, chưa cần |
| SAFE-Hair (~1,2 GB) | HuggingFace, GitHub, Dropbox | CC BY-NC; USC-HairSalon chỉ cho nghiên cứu nội bộ | Tránh |
| **Soft Porcelain v1** (3 ảnh da 2K) | `humanoit.dev/library/<sha256>` | **MIT** (`LICENSES.md:35`) | **Đã tải**, khớp SHA-256 → `xuong/ngoai/humanoit/tai_ve/soft_porcelain/` |
| Sora 05, Shadow Blonde | humanoit.dev/library | "Humanoit content terms", gắn lưới Epic | Không tải |
| Lexi, Footsie 2, Stocking (Sakura Rabbit), After Hours | không phân phối | riêng tư / chưa rà quyền | Không có nguồn |
| NeDO / NeDO-Metal (vải) | git clone theo commit | GPL-3 / Apache-2.0 | Không mượn |

- **Về Soft Porcelain:**
  - [ĐỌC] Đây là ô da **lặp liền mép**, không trải theo UV của lưới nào.
  - Repo ghép mép chồng bằng `packSample` (`src/skin/library.js:7-33`).
  - Ảnh chụp tham chiếu dùng để làm bộ ảnh không thuộc giấy phép (`LICENSES.md:35`).
  - [ĐỌC, tôi xem ảnh] Ảnh màu còn vài mảng tối mờ (bóng sót từ ảnh chụp), nên lọc bỏ tần số thấp trước khi lặp.

### 4. Thân và mặt

- **Hai "engine"** [ĐỌC]:
  - **`epic`** (MetaHuman): 54.412 đỉnh, 342 khớp, 429 kênh (`src/dna/index.js:34`). Mặt 24.049 đỉnh, 843 khớp FACIAL.
  - **`momentum`** (Meta MHR): 73.639 đỉnh, 147.274 tam giác, 127 khớp, 8 ảnh hưởng/đỉnh. Topology bị kiểm cứng (`src/body/archive.js:31-39`).
  - Hầu hết tính năng đắt chỉ chạy với `epic`: rig mặt, xuất game, preset Petite/Anime, chỉnh quần áo (`src/clothing/workspace.js:52`).
- **Bộ giải "số đo → dáng"** (`src/epic/solve.js:5-21,155-221`) [ĐỌC]:
  - Gauss-Newton dạng đối ngẫu: `K = R + J·P⁻¹·Jᵀ` với n ≤ 30 số đo, giải Cholesky nhỏ.
  - Prior kéo về dáng gốc (`inv[i]=1/(penalty·priorWeight+.01)`).
  - Ghim theo tầng: chiều cao giải trước, vòng sau, để không phá nhau.
  - Mặc định `priorWeight=1, semanticWeight=10, iterations=2`.
- **Đo thước dây** (`src/epic/sampling.js:33-131`): điểm đo là toạ độ barycentric trên tam giác, đường đo đi qua cạnh bằng bước nửa-cạnh, nên đạo hàm ổn định khi hình đổi.
- **"Fat"** (`solve.js:225-266`): chuẩn tối thiểu trên các mode bề mặt, giữ nguyên các vòng khác.
- **Biên thanh trượt theo chiều cao** (`src/epic/ranges.js:28-80`): mỗi số đo có `[low, high]` ở chiều cao nhỏ/lớn, nội suy theo chiều cao hiện tại.
- **Chỉnh cục bộ bằng hàm chuông** (`src/body/shape.js:34-113`, `src/epic/proportions.js:44-124`): `Δ = Σ hệ_số·bell(cao)·bell(x)·smooth(z)` trong hệ trục chi.
- **Ngực/mông động** (`src/epic/soft-body.js`, `tissue.js`, tham số `breast-physics.js:21-27`):
  - lồng ~25 nút/bên;
  - XPBD Stable Neo-Hookean, bước con 180 Hz.
- **MHR – nhánh sạch giấy phép** (`src/body/parameters.js:86-190`): ma trận thưa viết tay 29 thanh → 45 hệ số danh tính + 12 độ dài xương; chiều cao đặt cuối.
- **Trộn danh tính theo vùng** (`src/epic/regions.js:6-35`, `blendFields`): mặt nạ mềm, lerp từng kênh.
- **Mặt:**
  - Kéo mốc bằng PCA cục bộ + ridge, Cholesky cache (`src/head/sculpt.js:6-80`). Dữ liệu PCA là của Epic.
  - Khớp vào lưới quét bằng tổn thất Cauchy + bước hộp + chặn lật tam giác (`src/precision/solve/fit.js:45-170`, `solve/step.js:4-30`).
- **Số đo nhân trắc AIST** (`src/survey/targets.js:1-6`): "AIST 1997–98, young female cohort", nữ 19–26 tuổi.
  - Tuổi và khối lượng ghi là "unsupported" (`targets.js:59-60`).
  - Công cụ cắt tiết diện nằm ở `src/survey/slices.js`.
- **Hằng số Epic nhúng trong mã** [ĐỌC] (đừng chép):
  - bảng chỉ số đỉnh (`landmarks.js:12-30`, `survey/index.js`, `precision/balance/geometry.js`);
  - hằng mm gắn toạ độ lưới (`glutes.js`, `smile.js`);
  - `V=54412, B=342` (`conform/fit.js:9-10`);
  - hash 18 tệp DNA MetaHuman (`src/dna/fixed-hashes.js`).

### 5. Da

- **Mô hình quang phổ** (`src/skin/spectrum.js:15-26`) [ĐỌC]: melanin, pheomelanin, độ sâu, máu, oxy → phản xạ 31 dải (Beer–Lambert hai lớp) → CIE → sRGB tuyến tính.
- **SSS:**
  - LUT tiền tích phân (6 Gauss d'Eon, 129×65) (`src/skin/diffusion.js:5-30`);
  - Separable SSS (Jimenez, giấy phép BSD-2, phải giữ dòng ghi công) (`src/precision/scatter.js`, `kernel.js`).
- **Ô da lặp:** `packSample` chồng mép bằng cos-blend, tính độ dốc sau khi lặp để gradient nối liền (`src/skin/library.js:7-33`).

### 6. Tóc (chi tiết: `ghi_chu_doc/3_toc.md`)

- **Biểu diễn** [ĐỌC]:
  - 480 sợi dẫn + tối đa 20.000 sợi con, 24 điểm/sợi (`src/hair-studio/curves.js:8`).
  - Mọi chỉnh sửa là **nhật ký thao tác không phá huỷ**, phát lại lên sợi dẫn (`curves.js:81-121,472-525`).
- **Tóc theo đầu khi đổi dáng** (câu quan trọng nhất cho ta) [ĐỌC]:
  1. Gốc sợi gắn vào tam giác da đầu bằng barycentric. Tam giác được tìm bằng chiếu cực lên lưới 180×90 (`src/portrait/attachment.js:6-65`).
  2. Đổi hình đầu thì **vận chuyển độ dịch** của 3 đỉnh: `dst = s·src + Σ w_k·(h_k − s·a_k)` (`attachment.js:66-77`).
  3. Phần còn lại của sợi nhận độ dịch gốc **tắt dần**: `(1 − smooth(0, .29, t))` (`curves.js:506`). Khoảng 29% đầu sợi bám da, phần rơi giữ hình.
  4. Dựng lại SDF tiếp xúc (`contact.js:5-91`, lưới 6 mm) và bản đồ bán kính da cực (`scalp-field.js`), rồi `settle` ép sợi ra ngoài (`settle.js:114-181`).
  5. **Khi đang kéo thanh thì không khớp lại.** Tóc chỉ đi theo khung đầu cứng, thả tay mới refit (`src/hair-studio/index.js:229-235`).
  6. [SUY] Giới hạn: chiếu cực giả định da đầu "hình sao". Khung đầu dùng 4 chỉ số đỉnh MetaHuman (`portrait/surface.js:31-34`), nên không dùng lại nguyên được cho đầu khác.
- **Xoắn** kiểu GroomLab (Apache-2.0) (`lock-curl.js:38-90`): cả lọn dùng chung một độ dịch nên không bị pha triệt tiêu; có `keepLength`.
- **Sợi → thẻ** (`locks/build.js:10-30`, `cluster.js`, `frames.js`, `cards.js:124-345`, `cards-atlas.js`):
  - phân cụm có đường "seam" cứng;
  - khung T/N/B;
  - tiết diện elip theo 4 lát;
  - atlas có gutter.
- **Tóc cho game:**
  - lõi đặc dựng bằng surface nets từ mật độ sợi (`locks/game-core.js:8-93`);
  - dải viền chọn bằng lấy mẫu điểm xa nhất (`locks/game.js:64-118`);
  - GLB có `KHR_materials_anisotropy` (`locks/game-glb.js:242,253`).
- **Xương lắc tóc:** k-means có trọng số trên 4 điểm dọc sợi, dịch tối đa 36 mm (`locks/game-rig.js:16-58`). Gắn vào "head socket", không phải springBone VRM.
- **Động học:**
  - XPBD khoảng cách 3 nhịp (1, 2, 4), bước 1/120 s (`dynamics.js:9-110`);
  - chế độ lọn 1/60 s (`locks/motion.js`).
- **Nhập tóc lưới:**
  - `wig-fit.js:19-175` đặt tóc giả lên đầu nhờ phần rỗng bên trong.
  - Sau đó gọi **AnyHair WASM** (Apache-2.0 nhưng **không có mã nguồn C++** trong repo).

### 7. Quần áo (chi tiết: `ghi_chu_doc/4_quan_ao.md`)

- **Bốn họ** [ĐỌC]:
  - `loose`: rập 2D + NeDO;
  - `tailored`: cắt thủ tục + đẩy theo BVH;
  - `fitted`: vỏ cắt từ tam giác da;
  - `couture`: bộ giải JS.
  - Chỉ chỉnh được khi `engine==='epic'` (`src/clothing/workspace.js:52`).
- **Khoá băm** (`drape.js:14-57`, `rest-fit.js:7-63`): `fitKey/cutKey/drapeKey` gồm băm thân nghỉ + chỉ số lưới áo + thông số. Khoá lệch thì bỏ bản nướng cũ. Độ dời lưu int16 với đơn vị 0,01 mm.
- **Đẩy áo ra khỏi da:**
  - `project(tree, p, contacts, clearance=.002)` (`stretch-fit.js:29-62`): điểm gần nhất trên da; nếu khoảng cách có dấu nhỏ hơn khe hở thì đẩy dọc pháp tuyến.
  - Vùng chôn sâu thì gom theo ô 4 cm và đẩy chung với trọng số `(1−d²/r²)` (`fold-clearance.js:11-40`), để không nghiền nếp.
- **BVH refit cục bộ** (`cloth-contact.js:6-100`); kiểm trong/ngoài (`:159-185`); quét liên tục `sweep` (`:187-222`).
- **Vỏ vớ/tất** (`fitted-shell.js:113-300`): trích tam giác da theo băng toạ độ rồi cắt bằng đa giác. Mỗi đỉnh mới là tổ hợp barycentric của đỉnh da, nên **không bao giờ xuyên** khi đổi dáng.
- **ARAP có ghim** (`pose-pattern.js:9-90`): 20 lượt xoay cục bộ + Gauss-Seidel ω=1,65.
- **Bám da bằng lưới thưa 22 mm** (`tailored-bind.js:7-58`): mỗi góc ô gồm (tam giác gần nhất, barycentric, độ lệch trong hệ xoay theo xương trội); đỉnh áo nội suy tam tuyến 8 góc.
- **Cổng chất lượng** (`scripts/cloth-bake/solve.py:383-393`): từ chối kết quả khi tam giác vải cắt tam giác thân, khe hở < −0,1 mm, hoặc dịch > 100 mm.
- **Rập 2D:**
  - Bézier bậc 2 (`pattern.js:46-51`);
  - tam giác hoá (`pattern-mesh.js:64-207`);
  - hàn mũi may bằng union-find (`pattern-weld.js:22`);
  - nhún/ly (`pattern-gathers.js:7-31`).
  - Bố trí rập dùng hằng số của khối mẫu (`pattern-fit.js:92-169`).
- **Vải thật:** NeDO (GPL-3, Python/Warp/MLX), chỉ "nướng" 2 s hoặc 5 s, không thời gian thực. Tác giả thừa nhận vẫn có thể xuyên (`docs/companion.md:99,103`).

### 8. Xương, tư thế, hoạt ảnh, xuất (chi tiết: `ghi_chu_doc/5_xuong_xuat_giao_dien.md`)

- **Skin 3 chế độ:**
  - 4 trọng số: `bestFour` dùng QP với phần bù Schur trên ma trận Gram (`src/rig/reduce.js:10-58`), có đo sai số trên mặt đã hoạt hoạ (`:60-136`);
  - nhiều bộ `JOINTS_n` (`src/rig/multi.js:7-52`);
  - rig game 52 khớp.
- **Rig game:** bảng đổi tên sang Mixamo (pelvis→Hips, spine_01→Spine, clavicle→Shoulder, ball→ToeBase…), gộp trọng số về tổ tiên (`src/rig/game.js:3-60`).
- **Morph:** 51 morph ARKit ghi bằng sparse accessor (`src/rig/sparse.js:34-75`).
- **Khoá hình sau rig** (`src/rig/schema.js:73-79`).
- **Hoạt ảnh:**
  - Clip `Idle` thủ tục (sóng sin, chu kỳ nguyên, có chớp mắt) là clip dựng sẵn duy nhất (`src/motion/clip.js:8-10,29-100`).
  - Retarget theo chiều dài chuỗi + PBIK + giải tích 2 xương cho chân (`motion/retarget.js`, `retarget-pbik.js`).
  - Mẫu tư thế JSON `base + posture + bilateral + joints` (`src/posing/templates.js`, có `asian.pose.json`, `kawaii.pose.json`).
- **Xuất:**
  - GLB luôn là SkinnedMesh; ngoài ra OBJ, CSV, zip.
  - Bake vật liệu vào atlas UV (`studio/bake.js:61-147`).
  - **KHÔNG có VRM.** Tôi grep "vrm" trong src/scripts/services/docs/README: 0 kết quả.
  - Hộp thoại xuất bắt chấp nhận EULA Epic (`src/epic/export-terms.js`).
- **Toon/anime:** thanh dải bóng, viền, ink; làm mượt pháp tuyến chỉ cho shading (`studio/preview-fields.js:19-32`, `anime-lighting.js:21-60`).

### 9. Giao diện, hoàn tác

- **Hoàn tác:** chụp toàn bộ trạng thái JSON (`structuredClone`), sâu 90 bước (`src/app/editor.js:144-149,369-394`).
- **Khung giao diện:** `editor.js` ~1.000 dòng, một đối tượng `ctx` toàn cục. Mã viết nén, tên biến 1–2 chữ cái.

### 10. Test, CI, issue

- **Test** [ĐỌC]:
  - `node:test`, 504 tệp, trong đó tóc 87 và quần áo 77.
  - `test:public` (chạy được mà không cần gói nhân vật) chỉ là tập con khoảng 56 tệp (`package.json:31`).
  - Có Playwright QA chụp ảnh (`scripts/qa/*`).
  - Phần lớn test quan trọng cần dữ liệu Epic, ví dụ `form-v1.bin`. [CHƯA KIỂM] Tôi không chạy test nào.
- **CI** (`.github/workflows/ci.yml`): chỉ Ubuntu, Node 24, action ghim SHA, quyền `contents: read`. Chạy kiểm giấy phép → audit gói → `test:public` → build.
  - Thêm một workflow hàng tuần kiểm URL gói còn sống.
- **Issue:** không lên mạng đọc. Lịch sử PR cho thấy đang sửa Windows, Linux ARM, CUDA. Tính năng giọng nói chưa dùng được vì thiếu tệp ánh xạ (`docs/companion.md`).

### 11. Bảo mật

Tổng thể: phòng thủ phần cục bộ khá kỹ. Rủi ro chính nằm ở mô hình "web điều khiển máy" cộng với việc tin một nhà phát hành.

- **Phần làm tốt** [ĐỌC]:
  - Companion chỉ nghe `127.0.0.1`, kiểm Host/Origin để chống DNS-rebinding (`companion/server.mjs:91-93`), danh sách origin cố định (`main.mjs:21-29`).
  - Ghép cặp: người dùng bấm thật, token 32 byte buộc theo origin (`pairing.mjs:27-83`).
  - Có hạn mức yêu cầu. Không có tuyến đọc tệp hay chạy lệnh tuỳ ý.
  - Tiến trình con chạy bằng `execFile`, không qua shell, và lọc biến môi trường (`companion/native.mjs:37-52`).
  - Không có `eval` hay `new Function` trong mã sản xuất.
- **Rủi ro** [ĐỌC]:
  1. **Tự cập nhật mã:** ZIP lấy từ `humanoit.dev/companion/…`, chỉ kiểm SHA-256 do chính manifest ở đó cấp. **Không có chữ ký độc lập.**
  2. **Lệnh cài phải dán vào terminal** (`src/platform/web/install-command.js`). Lệnh `curl` + kiểm hash, nhưng hash đến từ cùng nguồn.
  3. **Quyền rộng sau khi duyệt:** site được dùng mọi dịch vụ Companion, kể cả **ghi khoá API** (`/api/humanoit/keys`, POST). Khoá lưu JSON thuần, quyền 0600 (`services/api-keys.mjs:44`).
  4. **MCP:** khi người dùng tick "Allow editor control", AI có thể sửa hoặc xoá dự án và gọi dịch vụ tốn tiền. Có nguy cơ prompt-injection qua nội dung dự án.
- **Telemetry** (`src/platform/web/usage.js:1-16`): chỉ chạy khi origin là `https://humanoit.dev`, tôn trọng DNT/GPC, tắt được, gửi id ngẫu nhiên + sự kiện.
- **Khoá ghi cứng:** grep `sk-`, `AIza`, `AKIA`, `ghp_`… cho 0 kết quả.

### 12. Cờ đỏ (theo yêu cầu)

| Cờ | Kết luận | Bằng chứng |
|---|---|---|
| MB-Lab / ManuelBastioni | **Không** [ĐỌC] | grep `mb.?lab\|manuel\|bastioni` toàn repo (cả tệp ẩn, trừ `.git`) = 0 |
| Tệp / dữ liệu Epic | **Có, ở trung tâm** [ĐỌC] | Dữ liệu không nằm trong repo mà tải từ CDN Epic (`services/character-catalog.mjs`). Mã `src/epic`, `src/head`, `src/dna`, `src/conform`, `src/rig/combined.js` gắn chặt lưới và hằng MetaHuman. Tác giả tự nhận chưa giải quyền (`docs/packages.md:115-116`). [SUY] EULA coi mã "dịch" từ mã Epic là Modified Code |
| Học sinh / vị thành niên | **Không thấy chữ hay tham số nào** [ĐỌC] | grep từ khoá tuổi/học đường không có ngữ cảnh đáng lo. AIST là người 19–26 tuổi. MHR chiều cao sàn 145 cm. **Nhưng** mẫu "Anime" có đầu +17,5%, vai −19,9, cổ −15,5 (`src/content/anime.js:3-8`), váy caro + choker, tư thế `kawaii`. `pattern-fit.js:8` cho chiều cao 0,65–1,45 × 170 cm. Repo không có rào tuổi nào. [CHƯA KIỂM] ảnh thumbs. → Không lấy "Anime/Petite" làm gốc; nếu mượn tỷ lệ thì tự đặt sàn |
| Mã độc | **Không thấy cửa hậu, không thấy gửi dữ liệu lén** [ĐỌC] | Xem mục 11. Rủi ro thuộc loại "tải rồi chạy" có chủ đích: tự cập nhật, lệnh cài. AnyHair WASM không có mã nguồn [CHƯA KIỂM hành vi] |
| IP mờ khác | Có [ĐỌC] | Stocking (Sakura Rabbit) "pending review". After Hours sinh bằng Nano Banana. SAFE-Hair NC. NeDO GPL. Hình vector "MBA RF illustration" (`src/precision/balance/overlay.js:4-5`; [SUY] mặt nạ Marquardt, có sở hữu trí tuệ thương mại). Lexi / Footsie riêng tư |
| Dịch vụ ngoài | Có, tuỳ chọn | `lips/nano.js` (Google), `wizard/generation.js` (Gemini/Tripo), `services/hair-studio.mjs`. Đều dùng khoá do người dùng nhập |

### 13. Đối chiếu với app của ta: cái đáng mượn

Mọi ý dưới đây là **thuật toán, tự viết lại bằng Rust**. Không chép hằng số hay bảng chỉ số đỉnh của nhánh `epic`. Mã MIT thì về chữ nghĩa được phép mượn, nhưng phần gắn Epic thì vô dụng với lưới của ta. Xếp theo lợi ích so với công:

| # | Ý tưởng | tệp:dòng | Công | Lấp chỗ nào của ta |
|---|---|---|---|---|
| 1 | Độ dịch gốc tắt dần dọc sợi/thẻ `1−smooth(0,.29,t)` | `src/hair-studio/curves.js:506` | 0,5 ngày | Lỗi tóc khi đổi dáng (phiên tóc). Thẻ MakeHuman: chỉ 2–3 hàng đầu bám da |
| 2 | Không refit tóc khi đang kéo thanh, chỉ refit lúc thả | `src/hair-studio/index.js:229-235` | 0,5 ngày | Bỏ 350–450 ms dựng lại trường khoảng cách mỗi lần kéo |
| 3 | Neo barycentric + vận chuyển độ dịch tam giác | `src/portrait/attachment.js:66-77` | 1–2 ngày | Tóc bám da đầu. Ta nên tìm tam giác bằng BVH thay cho chiếu cực |
| 4 | SDF 3D tiếp xúc + đẩy theo gradient | `src/hair-studio/contact.js:5-91` | 3–4 ngày | Lỗi thủng sau đỉnh đầu, xuyên vai |
| 5 | Vỏ đồ bó cắt từ tam giác da | `src/clothing/fitted-shell.js:113-300` | 3–4 ngày | Tất/găng/áo bó không bao giờ xuyên |
| 6 | Đẩy đỉnh áo ra khỏi da theo khe hở + gom vùng chôn sâu | `src/clothing/stretch-fit.js:29-62`, `fold-clearance.js:11-40` | 2–3 ngày | Áo xuyên thân sau đổi dáng; ý cho VAI-4.1 [SUY: dùng khoảng cách có dấu da–áo để đánh dấu da nằm dưới áo] |
| 7 | Cổng chất lượng: đo xuyên trước khi nhận kết quả | `scripts/cloth-bake/solve.py:383-393` | 1 ngày | Kiểm tự động thay "nhìn bằng mắt"; hợp KIEM-6.2 |
| 8 | Khoá băm cho bản khớp áo | `src/clothing/drape.js:14-57`, `rest-fit.js:7-63` | 0,5 ngày | Tránh khớp lại thừa, tránh dùng bản cũ sai |
| 9 | Lưới thưa bám da + xoay theo xương trội | `src/clothing/tailored-bind.js:7-58` | 2 ngày | Áo đi theo thân mượt ở nách và khe đùi |
| 10 | ARAP có ghim | `src/clothing/pose-pattern.js:9-90` | 1,5–2 ngày | Đưa áo sang tư thế khác không cần mô phỏng (DONG-9.3) |
| 11 | Bảng AIST (trung bình/độ lệch) làm mặc định + lấy mẫu ngẫu nhiên trong dải | `src/survey/targets.js:1-60` | 1 ngày | **GD-10.2** randomize, mặc định thân (số liệu công khai, cần ghi nguồn AIST) |
| 12 | Ma trận thưa "thanh meta → nhiều hệ số" | `src/body/parameters.js:86-190` | 2 ngày | **NGUON-8.1** meta-morph |
| 13 | Trộn danh tính theo vùng bằng mặt nạ mềm | `src/epic/regions.js:6-35` | 1–2 ngày | **GD-10.1** preset, trộn preset theo vùng |
| 14 | Bộ giải số đo → dáng (Gauss-Newton đối ngẫu + prior + tầng) + đo nửa-cạnh | `src/epic/solve.js:5-21,155-221`, `sampling.js:33-131` | 5–8 ngày | Thanh "gõ số đo"; mục mới, không có trong CHECKLIST |
| 15 | Biên thanh theo chiều cao | `src/epic/ranges.js:28-80` | 1 ngày | Thanh không ra dáng phi lý ở người thấp/cao |
| 16 | Màu da quang phổ | `src/skin/spectrum.js:15-26` | 1–2 ngày | **DA-7.2**: "RGB chỉnh kẹp trong dải màu da người thật" có sẵn nhờ mô hình |
| 17 | Ô da lặp chồng mép + ảnh Soft Porcelain (đã tải) | `src/skin/library.js:7-33` | 1–2 ngày | **DA-7.1** (nguồn MIT, có NGUON.md + sha256), **DA-7.2** |
| 18 | SSS LUT / Separable SSS | `src/skin/diffusion.js:5-30`, `src/precision/scatter.js` | 2–4 ngày | Da trông thật hơn (DA-7.x) |
| 19 | Bảng đổi tên xương Mixamo → làm bảng VRM humanoid | `src/rig/game.js:3-60` | 1–1,5 ngày | **XUAT-9.1/9.2** (phần tên xương; springBone vẫn tự làm) |
| 20 | Xương lắc tóc bằng k-means có trọng số | `src/hair-studio/locks/game-rig.js:16-58` | 2–3 ngày | **XUAT-9.1** springBone tóc (đổi sang chuỗi VRMC_springBone) |
| 21 | `bestFour` (4 trọng số tối ưu) | `src/rig/reduce.js:10-58` | 0,5–3 ngày | Chất lượng skin khi xuất GLB/VRM |
| 22 | Morph thưa (sparse accessor) | `src/rig/sparse.js:34-75` | 0,5 ngày | GLB/VRM nhỏ hơn (52 núm ARKit) |
| 23 | Mẫu tư thế JSON + clip Idle thủ tục | `src/posing/templates.js`, `src/motion/clip.js:29-100` | 1–1,5 ngày | **DONG-9.3** kho pose (định dạng), DONG-9.x |
| 24 | Retarget PBIK + chân 2 xương | `src/motion/retarget.js`, `retarget-pbik.js` | 3–5 ngày | **DONG-9.1** (.bvh Mixamo/CMU) |
| 25 | Sợi → thẻ; lõi đặc + dải viền; GLB anisotropy | `locks/build.js`, `cards.js`, `game-core.js:8-93`, `game-glb.js:242-380` | 8–15 + 5–8 + 2 ngày | Lớp sợi tóc của ta (chưa vào bản), tóc cho game |
| 26 | Ngực/mông XPBD Neo-Hookean | `src/epic/soft-body.js`, `tissue.js` | 4–6 ngày | Vật lý mềm (chưa có mục) |
| 27 | Bake vật liệu vào atlas UV; toon | `studio/bake.js:61-147`; `studio/anime-lighting.js:21-60` | 2–3; 2–4 ngày | Xuất vật liệu gọn; phong cách anime |
| 28 | Dự án ZIP băm nội dung; hoàn tác snapshot | `src/app/storage.js:549-662`; `src/app/editor.js:144-149,369-394` | 1; 0,5 ngày | Chỉ nếu khung hiện tại của ta thiếu [CHƯA KIỂM phía ta] |

**Gợi ý thứ tự:**
- Làm ngay mục 1 + 2: rẻ, đánh trúng lỗi tóc đang sửa. Việc này thuộc phiên tóc.
- Sau đó: mục 5–7 (áo), 11 + 16 + 17 (thanh ngẫu nhiên, da), 19–20 (VRM).
- Các mục còn lại để sau.

**Không mượn được gì** cho:
- MAT-11.2 (xương hàm/mắt): rig mặt là của Epic;
- XUAT-9.3, XUAT-9.5 [SUY: chỉ có ý "khoá hình sau rig" ở `rig/schema.js:73-79`];
- NGUON-9.1, NGUON-9.2 [SUY: chỉ có kỹ thuật barycentric chung như mục 3];
- VAI-4.2 [SUY: mẫu manifest ghim byte + sha256 của `services/pack-files.json` dùng được để lọc bộ đồ hỏng].

### 14. Không nên bắt chước

- Mọi thứ gắn dữ liệu, hằng số hay chỉ số đỉnh của Epic: `src/epic` (phần dữ liệu), `src/head`, `src/dna`, `src/conform`, `rig/combined.js`, `rig/morphs.js`.
- NeDO: GPL, mạng nơ-ron, Python, chỉ nướng, không thời gian thực.
- Cắt thủ tục từng món (`night/*.js`) và bố trí rập bằng hằng số của khối mẫu (`pattern-fit.js:109-160`): hàng nghìn số mm gắn thân Epic, không tổng quát.
- Kiến trúc "web + Companion tự cập nhật + lệnh dán terminal". App ta là ứng dụng máy, không cần.
- Phụ thuộc dịch vụ AI trả tiền (Gemini, Tripo) cho tính năng lõi.
- SAFE-Hair (phi thương mại); AnyHair WASM (không có mã nguồn).
- Kiểu mã: `ctx` toàn cục, tệp 1.000 dòng, một dòng nhiều lệnh, tên biến 1–2 chữ. Trái quy ước ≤ 200–300 dòng của ta.
- Hai mẫu "Anime/Petite" và tư thế `kawaii` làm gốc nhân vật.

### 15. Rủi ro khi mượn

- **Giấy phép:**
  - Mã Humanoit là MIT. Nếu chép gần nguyên văn thì phải giữ ghi chú bản quyền MIT.
  - GroomLab (xoắn tóc) và MHR là Apache-2.0: giữ NOTICE.
  - Separable SSS là BSD-2: giữ dòng ghi công.
  - Số liệu AIST: ghi nguồn.
  - Soft Porcelain là MIT, nhưng ảnh chụp gốc không thuộc giấy phép (`LICENSES.md:35`). [SUY] Rủi ro nhỏ: ta dựa vào lời tác giả rằng họ có quyền.
- **"Mùi Epic":** `src/epic/solve.js` là mã MIT, nhưng chính tác giả xếp nó vào diện "cần rà nguồn gốc riêng" (`docs/packages.md:115`). Vì vậy ta chỉ lấy ý toán học (Gauss-Newton + prior + tầng, vốn là kiến thức chung) và tự viết lại; không dịch từng dòng.
- **Hằng số tinh chỉnh tay** (0,29; ,753; ,88; 22 mm; 6 mm…) được chỉnh cho lưới MetaHuman ở thang mét. Sang lưới CharMorph của ta phải **đo lại**, đừng giữ nguyên.
- **Độ chín:** mã chưa ai dùng thật quá 5 ngày. Mọi con số tốc độ và chất lượng là [CHƯA KIỂM].

### 16. Mạnh / yếu / dở dang

- **Mạnh:**
  - Đường ống đầy đủ từ chỉnh dáng đến tóc, vải và xuất game.
  - Nhiều thuật toán đúng bài bản: giải số đo, bestFour, XPBD Neo-Hookean, vỏ vớ cắt từ da, cổng chất lượng.
  - Phòng thủ tải tệp kỹ: ghim hash, chặn ZIP bomb.
  - Test dày; chú thích "vì sao" trước nhiều hàm.
- **Yếu:**
  - Gần như mọi thứ đáng giá bị buộc vào dữ liệu Epic.
  - Nhánh Meta bị cắt gọn.
  - Không có VRM.
  - Chỉ chạy trên Chrome/Edge desktop, phải có Companion.
  - Mã nén khó đọc, hằng số ma thuật.
  - Vải không thời gian thực.
- **Dở dang:**
  - Giọng nói chưa dùng được.
  - Voice/Speech cần mô hình Epic.
  - Thiếu "Mouth Close" và "tongueRoll" (`rig-export.js:230`, `game.js:75`).
  - Vài tệp dữ liệu creator rỗng.
  - Tác giả thừa nhận vải vẫn có thể xuyên.
  - Không có CI cho Windows/Mac.

### 17. Đã tự kiểm lại và chưa kiểm

- **Đã mở tệp kiểm lại** (khớp với ghi chú của người đọc):
  - `src/body/archive.js:31-39`
  - `public/body/NOTICE.txt`
  - `src/dna/index.js:34`
  - `src/epic/solve.js:155-175`
  - `src/skin/spectrum.js:15-20`
  - `src/rig/reduce.js:10-16`
  - `src/rig/game.js:3-6`
  - `src/content/anime.js:3-8`
  - `src/platform/web/usage.js:1-16`
  - `src/precision/balance/overlay.js:4-5`
  - `src/motion/clip.js:8-10`
  - `src/hair-studio/curves.js:506`
  - `src/hair-studio/index.js:229-235`
  - `src/portrait/attachment.js:66-77`
  - `src/clothing/fitted-shell.js:113`
  - `src/clothing/stretch-fit.js:29-40`
  - `src/clothing/workspace.js:52`
  - `src/survey/targets.js:1-6,59-60`
  - `src/hair-studio/locks/game-glb.js:242,253`
  - `services/package-catalog.mjs:15`
  - `services/character-catalog.mjs` (CDN Epic)
  - `services/content-catalog.mjs:9,28-33`
  - `services/pack-files.json:236-250`
  - `src/skin/library.js:7-33`
  - `LICENSES.md:3-5,35`
  - `docs/packages.md:114-116,146,170-180`
  - Đầu hàm ở `drape.js:14`, `rest-fit.js:7`, `fold-clearance.js:11`, `tailored-bind.js:7`, `pose-pattern.js:9`, `rig/multi.js:7`, `posing/templates.js:1-4`, `body/parameters.js:86`, `epic/regions.js:6`, `storage.js:549`
- **Grep toàn repo:** MB-Lab = 0, "vrm" = 0, khoá ghi cứng = 0. Từ khoá tuổi/học đường không có ngữ cảnh đáng lo.
- **Không dùng LFS** (không có `.gitattributes`).
- **Chưa kiểm:**
  - Không chạy app, test hay bản dựng nào, nên mọi thông số tốc độ và chất lượng hình là theo mã/tài liệu.
  - Hành vi AnyHair WASM.
  - Ảnh thumbs trong `public/thumbs/`.
  - Nội dung 17 issue trên GitHub (không đọc trên mạng).
  - Từng dòng của 30 tệp `*-protocol.js` của MCP.
  - Giá trị biên chiều cao thực của thân Epic.
