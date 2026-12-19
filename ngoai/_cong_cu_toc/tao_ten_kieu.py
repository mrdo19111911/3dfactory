# Sinh ten_kieu.tsv tu bang duoi (chay: python -I tao_ten_kieu.py <ra.tsv>)
import sys
G = {  # nhom: (so dau, [(ten thu muc, ten Viet), ...] theo do dep giam dan)
 'dai_thang': (100, [('system_long01','Dài thẳng'),('culturalibre_hair_01','Dài thẳng đen mượt'),('elvs_daisy_hair','Dài thẳng rẽ giữa'),('elvs_lady_hippy_hair','Dài thẳng hippy'),('cortu_straight_bangs','Dài thẳng có mái'),('elvs_katherine_hair','Dài mái bằng ngang vai'),('punkduck_alpha7_long2','Dài thẳng sợi mảnh'),('punkduck_alpha7_long','Dài thẳng trùm đầu'),('elvs_hazel_hair','Dài thẳng đuôi mảnh'),('culturalibre_hair_18','Dài mái bằng nhiều lớp'),('o4saken_long01','Dài layer rối')]),
 'dai_song_xoan': (200, [('elvs_ashley_may_hair','Dài sóng lệch vai'),('elvs_adrienne_hair','Dài sóng nhẹ'),('culturalibre_hair_17','Dài sóng nhiều lớp'),('elvs_island_princess_hair','Dài đen buông thưa'),('punkduck_alpha7_curly2','Xoăn dài'),('punkduck_alpha7_curly','Xoăn dài sợi'),('elvs_inverted_curly_bob','Xoăn ngang vai gợn'),('cortu_strawberry_cloud_hair','Xoăn bồng'),('o4saken_curly01','Xoăn dày')]),
 'buoc_bim_bui': (300, [('system_ponytail01','Đuôi ngựa'),('elvs_50s_updo','Búi cao cổ điển'),('rehmanpolanski_hair_bun_brown','Búi thấp'),('system_braid01','Bím một bên'),('elvs_french_braid_variation','Bím Pháp'),('elvs_double_mh_braid','Hai bím'),('elvs_lara_hair','Bím dài sau lưng'),('elvs_unkempt_french_braid','Bím Pháp rối'),('elvs_reverse_french_braid_bun','Búi bím to'),('culturalibre_hair_13','Đuôi ngựa cao tém')]),
 'ngang_vai_bob': (400, [('toigo_blunt_bob','Bob thẳng'),('toigo_curled_under_bob','Bob cụp'),('toigo_inverted_bob','Bob xéo'),('toigo_blunt_bob_with_bangs','Bob thẳng có mái'),('toigo_curled_under_bob_with_bangs','Bob cụp có mái'),('toigo_inverted_bob_with_bangs','Bob xéo có mái'),('elvs_short_daisy_hair','Bob dài rẽ giữa'),('elvs_witchy_lil_bob','Bob mái bằng vàng'),('o4saken_chinesebob01','Bob dài tối'),('system_bob01','Bob tối xù'),('system_bob02','Bob sọc'),('littleright_bobcut_hair','Bob tròn đỏ')]),
 'ngan': (500, [('system_short03','Ngắn pixie nữ'),('system_short04','Ngắn bông tối')]),
 'toc_nam': (600, [('system_short01','Ngắn nam gọn'),('system_short02','Ngắn nam xù'),('culturalibre_hair_02','Nam ngắn xù'),('culturalibre_hair_05','Nam ngắn khối'),('elvs_grump_hair','Nam chải ngược'),('elvs_maxwell_hair','Nam gai đỏ'),('elvs_keylth_hair','Nam nửa búi dài'),('elvs_that_80s_babe_hair','Dài rối thập niên 80')]),
 'la_cach_dieu': (700, [('sonntag78_blond_with_headband','Vàng rối có băng đô'),('faydaen_hair_1','Vàng ngang vai thô'),('elvs_braided_rows','Cornrow hạt cườm'),('elvs_micky_afro','Hai búi tròn'),('system_afro01','Afro'),('cortu_shaggy_green_hair','Ngang vai rối xanh'),('cortu_short_messy_hair','Ngắn rối dải'),('sonntag78_junglebook_hair','Dài rối toon'),('culturalibre_hair_06','Ngắn lớp vảy hồng'),('learning_anime_hair','Bob anime hồng'),('elvs_braid_bun','Búi bím nón len'),('elvs_short_side_do','Bob đen xéo nặng'),('culturalibre_hair_14','Kiểu Superman'),('grinsegold_wig_bun_blonde_braids','Búi tóc giả'),('grinsegold_wig_bow_tie','Tóc giả nơ'),('culturalibre_hair_12','Hoạt hình xanh'),('culturalibre_hair_11','Kiểu Iroh'),('elvs_wavy_bob','Bob xù đen')]),
}
BO = {'culturalibre_hair_11': 'khong phai toc dau: khoi trang rach nhu so', 'culturalibre_hair_12': 'khoi hoat hinh xanh khong ra toc', 'elvs_wavy_bob': 'khoi den xu khong ra dang toc'}
L = ['id\tten\tnhom\tthu_tu\tdung\tghi_chu']
for nhom, (b, ds) in G.items():
    for i, (d, ten) in enumerate(ds, 1):
        assert len(ten) <= 22, ten
        L.append(f"mh_{d.replace('system_', '')}\t{ten}\t{nhom}\t{b+i}\t{0 if d in BO else 1}\t{BO.get(d, '')}")
open(sys.argv[1], 'w', encoding='utf-8', newline='\n').write('\n'.join(L) + '\n')
print(len(L) - 1)
