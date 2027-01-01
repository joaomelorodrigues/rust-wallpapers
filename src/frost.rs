//! Frostmourne, frozen into its ice. After Warcraft; drawn from scratch.

use crate::art::*;
use crate::stage::*;
use std::f64::consts::PI;

const NIGHT: Key = Key {
    hour: 0., sky: [0x030a1c, 0x05142e, 0x082444, 0x0c3658, 0x124a6a], far: 0x14486a, near: 0x061224,
    cloud: [0x0a2240, 0x12385a], light: [0.13, 0.27, 0.46],
};
const NOON: Key = Key {
    hour: 9.5, sky: [0x5ca8c6, 0x74b8d0, 0x94ccdc, 0xb6dee8, 0xdcf2f4], far: 0xc4e6ee, near: 0x2c6484,
    cloud: [0x9cd0e0, 0xe4f6f8], light: [1., 1., 1.],
};
const KEYS: [Key; 9] = [
    NIGHT,
    Key { hour: 5.2, ..NIGHT },
    Key {
        hour: 7.2, sky: [0x3c4c94, 0x6c68b0, 0xb084bc, 0xeca4b4, 0xffd0b8], far: 0xe4b0c4, near: 0x3c3c70,
        cloud: [0xa478b4, 0xffc4c0], light: [0.96, 0.76, 0.9],
    },
    NOON,
    Key { hour: 15.5, ..NOON },
    Key {
        hour: 18.2, sky: [0x4c5ca0, 0x8874b4, 0xc88cb0, 0xf8b098, 0xffdc9c], far: 0xf0bca8, near: 0x483c68,
        cloud: [0xb480a8, 0xffd0a4], light: [1.02, 0.78, 0.78],
    },
    Key {
        hour: 19.8, sky: [0x1c2058, 0x3c3078, 0x6c4490, 0xa85c98, 0xdc849c], far: 0x8c5c98, near: 0x201c48,
        cloud: [0x4c3478, 0xc0709c], light: [0.54, 0.44, 0.72],
    },
    Key { hour: 21.8, ..NIGHT },
    Key { hour: 24., ..NIGHT },
];

const PAINTS: [Paint; 47] = [
    // The mist at the foot of things.
    Paint::Depth(1.), Paint::Depth(0.86),
    // Mountains, in light and in shade; and the spire before them.
    Paint::Lit(0xf4fcff, 0.5), Paint::Lit(0xa0c8dc, 0.56), Paint::Lit(0x6498b8, 0.56),
    Paint::Lit(0x5c8cac, 0.5), Paint::Lit(0x34648c, 0.5), Paint::Lit(0x1c4870, 0.5),
    // Cliffs far and near: their snow, and four depths of ice.
    Paint::Lit(0xf4fcff, 0.3), Paint::Lit(0xa4dcec, 0.36), Paint::Lit(0x68b4d0, 0.36), Paint::Lit(0x3c88b0, 0.36), Paint::Lit(0x205c88, 0.36),
    Paint::Lit(0xf8feff, 0.08), Paint::Lit(0x9cdcf0, 0.12), Paint::Lit(0x54acd0, 0.12), Paint::Lit(0x2878a8, 0.12), Paint::Lit(0x144c7c, 0.12),
    // Snow.
    Paint::Lit(0xffffff, 0.), Paint::Lit(0xe0f2f8, 0.), Paint::Lit(0xbcdcea, 0.), Paint::Lit(0x98c4da, 0.), Paint::Lit(0x74a8c6, 0.), Paint::Lit(0x5088ae, 0.),
    // The ice that holds the sword, and the slabs. It keeps a little of the light of the runes.
    Paint::Lamp(0xecfeff, 0x78c8e8), Paint::Lamp(0x98e4f4, 0x3080b0), Paint::Lamp(0x48b4dc, 0x1c6094), Paint::Lamp(0x1c7cb4, 0x10406c), Paint::Lamp(0x0c4c80, 0x08264a),
    // The sword: iron, from its shine to its hollows, and the sky in it.
    Paint::Lamp(0xe8f6fc, 0xa8dcf4), Paint::Lamp(0x8ea2b2, 0x5c88a8), Paint::Lamp(0x506272, 0x34587a), Paint::Lamp(0x2a3646, 0x1a3250), Paint::Lamp(0x121a28, 0x081226),
    Paint::Lamp(0x50b0e0, 0x3c98d0),
    // Leather.
    Paint::Lamp(0x64524a, 0x38445c), Paint::Lamp(0x42363a, 0x242e46), Paint::Lamp(0x281f24, 0x121a30),
    // The blade: its edge, its left, its right, and what is in shade; then the band down it.
    Paint::Lamp(0xfafeff, 0xc4ecfc), Paint::Lamp(0xb8c8d4, 0x6c9cbc), Paint::Lamp(0x8ea2b2, 0x4c7ca0), Paint::Lamp(0x667c90, 0x305c84), Paint::Lamp(0x465a70, 0x204468),
    Paint::Lamp(0x34485e, 0x12304e), Paint::Lamp(0x1c2a3e, 0x0a1c36),
    // Runes and eyes, faint and bright.
    Paint::Lamp(0x3c88b4, 0x2878a8), Paint::Lamp(0xb4f4ff, 0xccfaff),
];
const MIST: u8 = PAINT;
const PEAK: u8 = PAINT + 2;
const SPIRE: u8 = PAINT + 5;
const FAR: u8 = PAINT + 8;
const CLIFF: u8 = PAINT + 13;
const SNOW: u8 = PAINT + 18;
const ICE: u8 = PAINT + 24;
const IRON: u8 = PAINT + 29;
const SHEEN: u8 = PAINT + 34;
const GRIP: u8 = PAINT + 35;
const STEEL: u8 = PAINT + 38;
const BAND: u8 = PAINT + 43;
const RUNE: u8 = PAINT + 45;

// The sword is measured from Blizzard's picture of its replica, in the pixels of that picture: the middle
// at 530, from 49 down. What comes later covers what came before.
const MIDDLE: f64 = 530.;
const TOP: f64 = 49.;
/// Where the sword goes into the ice.
const SUNK: f64 = 1262.;

/// The blade, whose sides are not the same.
const BLADE: [(u8, Shape); 13] = [
    (STEEL + 1, &[
        (492., 785.), (495., 812.), (484., 828.), (470., 840.), (455., 862.), (444., 880.), (438., 891.), (455., 896.), (476., 899.), (464., 905.), (472., 913.), (477., 926.),
        (480., 950.), (482., 1000.), (481., 1050.), (478., 1090.), (474., 1115.), (467., 1135.), (452., 1143.), (462., 1160.), (473., 1185.), (478., 1215.), (482., 1310.), (531., 1310.), (531., 785.),
    ]),
    (STEEL + 3, &[
        (568., 785.), (566., 808.), (575., 830.), (588., 838.), (600., 838.), (612., 828.), (623., 811.), (620., 835.), (610., 875.), (598., 912.), (597., 930.), (613., 939.),
        (595., 971.), (586., 1000.), (584., 1020.), (588., 1036.), (597., 1043.), (609., 1039.), (602., 1055.), (593., 1078.), (593., 1090.), (600., 1096.), (611., 1091.), (601., 1112.), (594., 1130.),
        (596., 1141.), (612., 1148.), (602., 1160.), (595., 1180.), (590., 1220.), (584., 1310.), (531., 1310.), (531., 785.),
    ]),
    // The edge on the left, where the light is, and the shade under the hook.
    (STEEL, &[(484., 828.), (470., 840.), (455., 862.), (444., 880.), (438., 891.), (448., 893.), (462., 870.), (480., 848.), (492., 838.)]),
    (STEEL + 3, &[(476., 899.), (464., 905.), (472., 913.), (477., 926.), (486., 926.), (484., 908.)]),
    (STEEL, &[(477., 926.), (482., 1000.), (478., 1090.), (467., 1135.), (476., 1135.), (487., 1090.), (491., 1000.), (486., 926.)]),
    // Below the last hook the blade is ground anew.
    (STEEL + 2, &[(452., 1143.), (500., 1200.), (516., 1250.), (520., 1310.), (482., 1310.), (478., 1215.), (462., 1160.)]),
    (STEEL, &[(452., 1143.), (470., 1152.), (502., 1196.), (498., 1206.)]),
    (STEEL + 2, &[(612., 1148.), (566., 1200.), (548., 1250.), (544., 1310.), (584., 1310.), (590., 1220.), (602., 1160.)]),
    // The teeth on the right: the shade behind each.
    (STEEL + 4, &[(623., 811.), (620., 835.), (610., 875.), (598., 912.), (597., 930.), (588., 925.), (590., 900.), (604., 860.), (610., 835.)]),
    (STEEL + 4, &[(595., 971.), (586., 1000.), (584., 1020.), (588., 1036.), (579., 1036.), (575., 1015.), (577., 995.), (586., 968.)]),
    // The band, wide at its foot, and the light on its right side.
    (STEEL + 1, &[(568., 830.), (558., 880.), (555., 920.), (555., 1120.), (560., 1160.), (572., 1202.), (560., 1202.), (547., 1160.), (546., 920.), (550., 870.)]),
    (BAND, &[(494., 800.), (566., 800.), (560., 850.), (551., 915.), (551., 1120.), (556., 1160.), (567., 1202.), (555., 1235.), (548., 1310.), (522., 1310.), (513., 1235.), (498., 1202.), (508., 1160.), (511., 1120.), (510., 915.), (504., 850.)]),
    (BAND + 1, &[(494., 800.), (504., 850.), (510., 915.), (511., 1120.), (508., 1160.), (498., 1202.), (506., 1202.), (515., 1160.), (518., 1120.), (517., 915.)]),
];

/// The left half of all the rest, with its colour there and in the right half.
const HALF: [(u8, u8, Shape); 47] = [
    // The curved blades under the guard: the top in light, what is cut in them, and under it.
    (STEEL + 2, STEEL + 3, &[
        (490., 712.), (450., 712.), (427., 706.), (395., 725.), (360., 748.), (325., 778.), (300., 800.), (274., 822.), (300., 814.), (330., 799.), (360., 787.), (395., 778.), (425., 774.), (440., 778.), (455., 786.), (470., 788.), (490., 800.),
    ]),
    (STEEL, STEEL, &[(427., 706.), (395., 725.), (360., 748.), (325., 778.), (300., 800.), (274., 822.), (312., 799.), (345., 772.), (375., 748.), (400., 737.), (430., 729.), (465., 730.), (465., 722.), (440., 718.)]),
    (BAND + 1, BAND + 1, &[(346., 768.), (372., 748.), (400., 737.), (430., 731.), (468., 733.), (480., 764.), (450., 758.), (420., 756.), (385., 759.)]),
    (IRON + 2, IRON + 2, &[(385., 754.), (402., 742.), (412., 750.), (426., 738.), (440., 750.), (456., 740.), (462., 750.), (440., 756.), (424., 750.), (406., 755.)]),
    // The arm of the guard, its leather, and the fist at its end with a horn up and claws down.
    (IRON + 3, IRON + 4, &[(380., 530.), (470., 524.), (470., 606.), (450., 600.), (430., 586.), (385., 574.)]),
    (IRON + 2, IRON + 3, &[(405., 575.), (430., 545.), (445., 560.), (450., 590.), (430., 586.)]),
    (GRIP, GRIP + 1, &[(343., 531.), (384., 531.), (384., 551.), (343., 551.)]),
    (GRIP + 2, GRIP + 2, &[(343., 551.), (384., 551.), (384., 573.), (343., 573.)]),
    (IRON + 3, IRON + 3, &[(343., 524.), (353., 526.), (353., 578.), (343., 580.)]),
    (IRON + 2, IRON + 2, &[(296., 526.), (318., 520.), (345., 526.), (347., 575.), (335., 584.), (310., 583.), (297., 578.)]),
    (IRON + 1, IRON + 1, &[(304., 538.), (318., 527.), (336., 532.), (338., 548.), (322., 556.), (306., 552.)]),
    (IRON + 3, IRON + 3, &[(306., 566.), (344., 560.), (346., 575.), (335., 584.), (310., 583.)]),
    (IRON + 3, IRON + 3, &[(364., 499.), (340., 493.), (318., 497.), (302., 511.), (290., 534.), (312., 534.), (322., 517.), (338., 505.)]),
    (IRON + 1, IRON + 1, &[(345., 494.), (318., 497.), (302., 511.), (294., 526.), (304., 526.), (314., 509.), (330., 501.)]),
    (IRON + 3, IRON + 4, &[(298., 530.), (283., 548.), (275., 570.), (278., 592.), (272., 606.), (282., 630.), (292., 610.), (297., 590.), (304., 572.), (310., 545.)]),
    (IRON + 1, SHEEN, &[(290., 540.), (283., 548.), (275., 570.), (277., 588.), (284., 588.), (286., 566.), (294., 550.)]),
    // The shield behind the skull: its edge, and the dark in it.
    (STEEL + 1, STEEL + 2, &[
        (470., 602.), (456., 612.), (441., 626.), (427., 648.), (417., 668.), (411., 683.), (432., 686.), (446., 694.), (456., 706.), (464., 724.), (476., 748.), (483., 775.), (490., 806.), (506., 850.), (530., 930.), (530., 602.),
    ]),
    (STEEL, SHEEN, &[(470., 602.), (456., 612.), (441., 626.), (427., 648.), (417., 668.), (411., 683.), (422., 682.), (434., 660.), (450., 632.), (466., 612.)]),
    (BAND + 1, BAND + 1, &[(472., 608.), (452., 634.), (433., 667.), (448., 673.), (460., 685.), (475., 712.), (490., 760.), (510., 830.), (530., 905.), (530., 608.)]),
    (IRON, IRON + 1, &[(452., 632.), (462., 628.), (465., 638.), (455., 643.)]),
    (IRON, IRON + 1, &[(442., 654.), (452., 650.), (455., 661.), (445., 665.)]),
    (IRON + 1, IRON + 2, &[(458., 670.), (467., 667.), (470., 677.), (461., 680.)]),
    (IRON + 2, IRON + 2, &[(466., 645.), (474., 645.), (490., 690.), (496., 722.), (488., 722.), (480., 695.)]),
    (IRON + 2, IRON + 2, &[(495., 742.), (502., 742.), (508., 775.), (501., 775.)]),
    (IRON, IRON + 1, &[(514., 812.), (522., 812.), (522., 821.), (514., 821.)]),
    (IRON + 1, IRON + 1, &[(526., 834.), (530., 834.), (530., 850.), (526., 850.)]),
    // The skull: a brow in the light, cheeks, the long bone of its nose, the eye, and the jaws open.
    (IRON + 2, IRON + 2, &[(530., 575.), (478., 596.), (474., 615.), (478., 640.), (486., 662.), (498., 682.), (500., 720.), (502., 760.), (512., 784.), (530., 790.)]),
    (IRON + 1, IRON + 2, &[(530., 590.), (500., 600.), (480., 606.), (482., 624.), (502., 640.), (522., 662.), (530., 664.)]),
    (IRON, IRON + 1, &[(488., 610.), (504., 612.), (520., 640.), (524., 656.), (514., 652.), (498., 632.)]),
    (IRON + 1, IRON + 2, &[(499., 684.), (508., 690.), (510., 752.), (518., 774.), (512., 784.), (502., 760.), (500., 720.)]),
    (IRON + 4, IRON + 4, &[(480., 628.), (496., 636.), (520., 660.), (520., 679.), (504., 678.), (489., 662.)]),
    (IRON + 3, IRON + 3, &[(510., 690.), (518., 684.), (516., 724.), (514., 756.), (510., 750.)]),
    (IRON + 4, IRON + 4, &[(519., 716.), (530., 722.), (530., 766.), (521., 762.), (516., 745.)]),
    (IRON, IRON + 1, &[(530., 650.), (524., 664.), (521., 690.), (522., 712.), (526., 730.), (530., 734.)]),
    // The grip, and what it stands in.
    (GRIP + 1, GRIP + 1, &[(501., 158.), (530., 158.), (530., 490.), (501., 490.)]),
    (IRON + 3, IRON + 4, &[(494., 486.), (530., 484.), (530., 575.), (512., 545.), (500., 520.)]),
    (IRON + 1, IRON + 2, &[(530., 512.), (518., 516.), (512., 530.), (522., 556.), (530., 590.)]),
    // Three rings with their spikes.
    (IRON + 2, IRON + 3, &[(493., 194.), (530., 194.), (530., 223.), (493., 223.), (493., 214.), (480., 212.), (480., 205.), (493., 201.)]),
    (IRON + 2, IRON + 3, &[(489., 283.), (530., 283.), (530., 338.), (489., 338.), (489., 317.), (471., 313.), (471., 305.), (489., 301.)]),
    (IRON + 2, IRON + 3, &[(493., 403.), (530., 403.), (530., 432.), (493., 432.), (493., 423.), (480., 421.), (480., 414.), (493., 410.)]),
    // The pommel, its cap and the skulls round it.
    (IRON + 2, IRON + 3, &[(530., 49.), (520., 53.), (516., 64.), (505., 75.), (493., 87.), (481., 95.), (477., 104.), (475., 116.), (478., 132.), (484., 144.), (493., 146.), (497., 160.), (530., 160.)]),
    (IRON, IRON + 1, &[(530., 49.), (520., 53.), (516., 64.), (530., 64.)]),
    (IRON + 1, IRON + 2, &[(516., 66.), (522., 66.), (512., 86.), (486., 98.), (484., 94.), (500., 82.)]),
    (IRON + 4, IRON + 4, &[(480., 98.), (530., 96.), (530., 148.), (512., 148.), (496., 136.), (490., 104.), (480., 104.)]),
    (IRON + 1, SHEEN, &[(476., 108.), (488., 106.), (491., 130.), (484., 142.), (476., 128.)]),
    (IRON, IRON + 1, &[(530., 102.), (518., 105.), (512., 116.), (514., 130.), (521., 134.), (522., 143.), (530., 143.)]),
    (IRON + 4, IRON + 4, &[(518., 118.), (526., 118.), (526., 127.), (518., 127.)]),
];
/// The horn that goes out over the arm, and the one that comes down on the skull.
const OUTER: Shape = &[
    (468., 463.), (440., 459.), (418., 466.), (404., 481.), (396., 505.), (388., 535.), (378., 564.), (366., 586.), (354., 588.), (361., 601.), (378., 597.), (396., 580.), (408., 558.), (418., 538.), (428., 521.), (442., 512.), (468., 512.),
];
const INNER: Shape = &[
    (470., 458.), (461., 472.), (460., 520.), (463., 560.), (474., 590.), (500., 604.), (522., 592.), (528., 576.), (518., 550.), (506., 530.), (498., 510.), (491., 485.), (482., 465.),
];

/// The ice behind the blade and before it, in the same measure.
const BEHIND: [(u8, Shape); 7] = [
    (ICE + 2, &[(404., 1330.), (418., 1262.), (440., 1232.), (462., 1196.), (478., 1240.), (490., 1330.)]),
    (ICE + 1, &[(418., 1262.), (440., 1232.), (462., 1196.), (458., 1262.), (440., 1330.), (404., 1330.)]),
    (ICE + 3, &[(570., 1330.), (582., 1226.), (606., 1178.), (626., 1236.), (648., 1262.), (664., 1330.)]),
    (ICE + 1, &[(570., 1330.), (582., 1226.), (606., 1178.), (604., 1250.), (596., 1330.)]),
    (ICE + 3, &[(640., 1330.), (654., 1262.), (684., 1236.), (700., 1290.), (716., 1330.)]),
    (ICE + 1, &[(640., 1330.), (654., 1262.), (684., 1236.), (672., 1290.), (664., 1330.)]),
    (ICE + 3, &[(480., 1240.), (580., 1240.), (580., 1330.), (480., 1330.)]),
];
const BEFORE: [(u8, Shape); 13] = [
    (ICE + 3, &[(352., 1350.), (366., 1300.), (398., 1274.), (430., 1286.), (470., 1262.), (496., 1284.), (520., 1250.), (548., 1278.), (584., 1256.), (612., 1284.), (654., 1272.), (690., 1300.), (712., 1350.)]),
    // Faces that look up, then the ones that look left, then the edges.
    (ICE + 1, &[(366., 1300.), (398., 1274.), (430., 1286.), (418., 1306.), (384., 1312.)]),
    (ICE + 2, &[(352., 1350.), (366., 1300.), (384., 1312.), (392., 1350.)]),
    (ICE + 2, &[(430., 1286.), (470., 1262.), (464., 1312.), (440., 1350.), (418., 1306.)]),
    (ICE + 1, &[(470., 1262.), (496., 1284.), (490., 1310.), (464., 1312.)]),
    (ICE + 1, &[(496., 1284.), (520., 1250.), (526., 1300.), (508., 1350.), (490., 1310.)]),
    (ICE + 2, &[(520., 1250.), (548., 1278.), (546., 1322.), (526., 1300.)]),
    (ICE + 1, &[(548., 1278.), (584., 1256.), (580., 1300.), (562., 1330.), (546., 1322.)]),
    (ICE + 4, &[(584., 1256.), (612., 1284.), (606., 1350.), (580., 1300.)]),
    (ICE + 2, &[(612., 1284.), (654., 1272.), (650., 1310.), (624., 1330.)]),
    (ICE, &[(366., 1300.), (398., 1274.), (430., 1286.), (430., 1294.), (398., 1283.), (368., 1308.)]),
    (ICE, &[(496., 1284.), (520., 1250.), (523., 1262.), (500., 1296.)]),
    (ICE, &[(548., 1278.), (584., 1256.), (584., 1266.), (550., 1290.)]),
];
/// The tower of ice far off, 200 wide and 300 high, in light and in shade.
const TOWER: [(u8, Shape); 8] = [
    (SPIRE + 1, &[(10., 300.), (22., 236.), (30., 188.), (38., 232.), (50., 206.), (58., 138.), (66., 190.), (76., 150.), (84., 74.), (92., 104.), (100., 0.), (109., 100.), (117., 62.), (124., 150.), (134., 176.), (143., 122.), (152., 204.), (164., 232.), (172., 184.), (180., 240.), (192., 300.)]),
    (SPIRE + 2, &[(100., 0.), (109., 100.), (117., 62.), (124., 150.), (134., 176.), (143., 122.), (152., 204.), (164., 232.), (172., 184.), (180., 240.), (192., 300.), (120., 300.), (104., 180.)]),
    (SPIRE, &[(100., 0.), (92., 104.), (88., 190.), (94., 270.), (100., 180.)]),
    (SPIRE, &[(58., 138.), (50., 206.), (46., 270.), (56., 230.)]),
    (SPIRE, &[(84., 74.), (76., 150.), (74., 220.), (82., 160.)]),
    (SPIRE, &[(30., 188.), (22., 236.), (16., 290.), (28., 250.)]),
    (SPIRE + 1, &[(117., 62.), (113., 140.), (118., 230.), (120., 150.)]),
    (SPIRE + 1, &[(143., 122.), (138., 190.), (142., 260.), (146., 200.)]),
];

/// Seven marks of three by three; they mean nothing.
const RUNES: [[u8; 3]; 7] = [[0b101, 0b011, 0b110], [0b011, 0b110, 0b010], [0b001, 0b101, 0b011], [0b100, 0b111, 0b001], [0b011, 0b010, 0b110], [0b110, 0b101, 0b011], [0b010, 0b110, 0b101]];

/// Shapes, each with the box it is in: left, right, top and bottom.
struct Drawing(Vec<([f64; 4], u8, u8, Shape)>);

impl Drawing {
    fn new(parts: impl Iterator<Item = (u8, u8, Shape)>) -> Self {
        Drawing(parts.map(|(left, right, shape)| {
            let far = |start: f64, f: fn(f64, f64) -> f64, of: fn(&(f64, f64)) -> f64| shape.iter().map(of).fold(start, f);
            ([far(1e9, f64::min, |p| p.0), far(-1e9, f64::max, |p| p.0), far(1e9, f64::min, |p| p.1), far(-1e9, f64::max, |p| p.1)], left, right, shape)
        }).collect())
    }
    /// Only what a pixel can see, or the many looks at it take too long.
    fn near(&self, x: f64, y: f64, size: f64) -> Self {
        Drawing(self.0.iter().filter(|([a, b, c, d], ..)| x <= *b && x + size >= *a && y <= *d && y + size >= *c).copied().collect())
    }
    /// The two colours of the last shape over a point.
    fn at(&self, x: f64, y: f64) -> Option<(u8, u8)> {
        self.0.iter().rev().find(|part| inside(part.3, x, y)).map(|part| (part.1, part.2))
    }
}

/// The colour number at a point of the sword; 0 is none.
fn sword(blade: &Drawing, half: &Drawing, x: f64, y: f64) -> u8 {
    let left = x < MIDDLE;
    let mx = if left { x } else { 2. * MIDDLE - x };
    if (455. ..606.).contains(&y) {
        // Ribs go across both horns. The one on the skull is nearer and lighter, with a dark line round it.
        let rib = |at: f64, light: u8| IRON + (light + (at.rem_euclid(1.) < 0.34) as u8).min(4);
        if inside(INNER, mx, y) {
            let across = (x - if left { 460. } else { 2. * MIDDLE - 498. }) / 38. - (y - 530.).max(0.) / if left { 110. } else { -110. };
            let out = if left { across } else { 1. - across };
            return rib((y - (mx - 480.) * 0.35) / 23., if out < 0.14 { 4 } else if across < 0.56 { 0 } else if across < 0.84 { 1 } else { 2 });
        }
        if inside(OUTER, mx, y) {
            let (dx, dy) = (456. - mx, 548. - y);
            // Round the arc, and below it straight on; `rim` is the way in from its outer side.
            let (turn, rim) = if y < 540. { (dy.atan2(dx) * 62., 1.5 - dx.hypot(dy) / 60.) } else { ((540. - y) * 0.9 + 5., (mx - 384. + (y - 540.) * 0.55) / 36.) };
            return rib(turn / 23., if rim < 0.4 { 1 } else if rim < 0.72 { 2 } else { 3 } + if left { 0 } else { 1 });
        }
    }
    match half.at(mx, y) {
        // Leather, wound round.
        Some((GRIP_BACK, _)) => match x {
            _ if (y + (x - MIDDLE) * 0.2).rem_euclid(30.) < 8. => GRIP + 2,
            _ if x < 524. => GRIP,
            _ if x < 543. => GRIP + 1,
            _ => GRIP + 2,
        },
        Some((a, b)) => ring(x, y).unwrap_or(if left { a } else { b }),
        None => blade.at(x, y).map_or(0, |p| p.0),
    }
}
const GRIP_BACK: u8 = GRIP + 1;

/// What is on the three rings of the grip: rims, a stud in the middle, and light.
fn ring(x: f64, y: f64) -> Option<u8> {
    let (top, high, stud) = [(194., 29., 7.), (283., 57., 11.5), (403., 29., 7.)].into_iter().find(|r| y >= r.0 && y <= r.0 + r.1)?;
    let (d, down) = ((x - MIDDLE).hypot(y - top - high * 0.5), (y - top) / high);
    if !(489. ..571.).contains(&x) {
        return Some(IRON + 1);
    }
    Some(match d / stud {
        d if d < 0.5 => IRON + 4,
        d if d < 1.1 => IRON,
        _ if down < 0.2 => IRON + 1,
        _ if down > 0.82 => IRON + 4,
        _ if x < 506. => IRON + 1,
        _ if (543. ..552.).contains(&x) => SHEEN,
        _ => if x < MIDDLE { IRON + 2 } else { IRON + 3 },
    })
}

fn shade(v: f64, steps: u8, x: i32, y: i32) -> u8 {
    (v * steps as f64 + (dither(x, y) - 0.5) * 0.6).floor().clamp(0., steps as f64 - 1.) as u8
}

/// A mountain, its left side in the light, that ends in the mist.
fn peak(stage: &mut Stage, (x, base): (f64, f64), tall: f64, half: f64, seed: f64) {
    for j in 0..round(tall) {
        let k = j as f64 / tall;
        let y = round(base - tall) + j;
        let rough = |side: f64| half * k * (0.66 + 0.34 * k) * (0.72 + 0.4 * noise(k * 5. + seed, side) + 0.16 * hash((k * 14.).floor() + seed, side)) + 0.6;
        let ridge = x + (noise(k * 6., seed) - 0.5) * half * 0.4 * k;
        for px in round(ridge - rough(3.))..=round(ridge + rough(9.)) {
            let away = (px as f64 - ridge) / half;
            // Ribs of rock run down from the ridge.
            let rock = noise(away / (k + 0.15) * 4. + seed, k * 3.) - 0.5;
            let v = if away < 0. { 0.2 } else { 0.68 } + rock * 0.9;
            let cell = if k > 0.72 + rock * 0.3 + dither(px, y) * 0.24 { MIST } else { PEAK + shade(v, 3, px, y) };
            stage.set(px, y, cell);
        }
    }
}

/// A shard of ice that leans: a lit face, a dark one, and the edge between them.
fn shard(stage: &mut Stage, (x, foot): (f64, f64), tall: f64, half: f64, lean: f64, cell: u8) {
    for j in 0..round(tall) {
        let k = j as f64 / tall;
        // Broken off on a slant, then hardly wider.
        let wide = half * if k < 0.3 { k / 0.3 * 0.72 } else { 0.72 + (k - 0.3) * 0.4 };
        let (y, mid) = (round(foot - tall) + j, x + lean * (1. - k));
        let ridge = mid - wide * 0.15 + half * 0.25 * (0.5 - k);
        for px in round(mid - wide)..=round(mid + wide) {
            let u = px as f64 - ridge;
            let band = noise(u / 3. + x, (j as f64 + u * 0.8) / 7.) - 0.5;
            let v = if u.abs() < 0.6 { 0.1 } else if u < 0. { 0.4 } else { 0.76 } + band * 0.45 + (k - 0.5) * 0.12;
            stage.set(px, y, cell + shade(v, 5, px, y));
        }
    }
}

/// A slab of ice that lies: snow on its top, a bright lip and a broken front.
fn slab(stage: &mut Stage, (from, to): (f64, f64), top: f64, deep: f64, high: f64, seed: f64) {
    for x in round(from)..=round(to) {
        let px = x as f64;
        let edge = (px - from).min(to - px);
        // Corners cut on a slant, and a lip of straight pieces.
        let cut = (deep * 0.9 - edge * 0.55).max(0.);
        let piece = |n: f64| hash(n, seed) * deep * 0.7;
        let at = px / (deep * 1.9);
        let lip = round(top + deep + mix(piece(at.floor()), piece(at.floor() + 1.), at.fract()) - cut * 0.35);
        let end = round(top + deep + high - cut * 0.4 + hash((px / 5.).floor(), seed) * 1.6);
        for y in round(top + cut)..=end {
            let cell = if y < lip {
                let snow = noise(px / 16. + seed, y as f64 / 4.);
                if snow > 0.6 { SNOW + shade(0.1 + (1. - snow) * 0.3, 6, x, y) } else { ICE + 1 }
            } else if y == lip {
                SNOW
            } else {
                let face = hash((px / (3. + deep * 0.6) + (y - lip) as f64 * 0.12).floor(), seed + 4.);
                CLIFF + 1 + shade(0.4 + face * 0.42 + (y - lip) as f64 / high * 0.5, 4, x, y)
            };
            stage.set(x, y, if y == end { SNOW + 5 } else { cell });
        }
    }
}

/// Dust that the wind takes along the ground, as one wide picture that goes round.
struct Dust {
    first: i32,
    speed: f64,
    cells: Vec<u8>,
}

impl Dust {
    fn new(w: i32, first: i32, rows: i32, size: (f64, f64), speed: f64) -> Self {
        let row = w + w / 2;
        let wide = row as f64;
        let mut cells = vec![0; (row * rows) as usize];
        for y in 0..rows {
            // None at its first and last row.
            let there = (y as f64 / rows as f64 * PI).sin().sqrt();
            for x in 0..row {
                let at = |x: f64| fractal(x / size.0, (y as f64 + x * 0.02) / size.1 + first as f64);
                let seam = smooth(wide * 0.8, wide, x as f64);
                let v = if seam > 0. { mix(at(x as f64), at(x as f64 - wide), seam) } else { at(x as f64) };
                cells[(y * row + x) as usize] = ((v * there - 0.52) * 16. + dither(x, y)).floor().clamp(0., 3.) as u8;
            }
        }
        Dust { first, speed, cells }
    }

    fn draw(&self, canvas: &mut Canvas, now: f64, colour: Rgb) {
        let (w, row) = (canvas.width as usize, (canvas.width + canvas.width / 2) as usize);
        let steps = [1., 2., 3.].map(|n| colour.map(|c| c * n / 3.));
        // It comes from the left.
        let shift = row - 1 - (now * self.speed) as usize % row;
        for (y, line) in self.cells.chunks_exact(row).enumerate() {
            let y = y + self.first as usize;
            if y >= canvas.height as usize {
                return;
            }
            for (x, v) in line[shift..].iter().chain(line).take(w).enumerate() {
                if *v > 0 {
                    canvas.add(y * w + x, steps[*v as usize - 1]);
                }
            }
        }
    }
}

pub struct Frost {
    stage: Stage,
    clouds: Streaks,
    dust: [Dust; 2],
    /// Every pixel of the sword, over the lights behind it.
    sword: Vec<usize>,
    /// The pixels of the runes, each with the number of its rune; the eyes are number 7.
    runes: Vec<(usize, u8)>,
    foot: (i32, i32),
    tall: f64,
    floor: f64,
}

impl Frost {
    pub fn new(w: i32, h: i32) -> Self {
        let (wide, floor) = (w as f64, (h - LIFT) as f64);
        // What is in the middle keeps its shape on a narrow or a very wide screen.
        let unit = wide.min(floor * 1.72);
        let mid = |x: f64| wide * 0.5 + x * unit;
        let tall = floor * 0.54;
        let foot = (w / 2, round(h as f64 * 0.5 + tall * 0.5));
        let stand = foot.1 as f64;
        let level = stand - floor * 0.25;
        let mut stage = Stage::new(w, h, round(level), &KEYS, &PAINTS);
        let reach = wide / unit * 0.5;

        // Mountains in the mist, lower behind the sword.
        for i in 0..round(reach * 2. / 0.11) + 2 {
            let n = i as f64;
            let x = -reach + n * 0.11 + (hash(n, 1.) - 0.5) * 0.06;
            let high = floor * (0.1 + hash(n, 2.) * 0.12 + smooth(0.08, 0.4, x.abs()) * 0.12);
            peak(&mut stage, (mid(x), level + floor * 0.02), high, high * 1.1, n * 3.7);
        }
        // The spire.
        let (size, high) = (300. / (floor * 0.43), round(floor * 0.43));
        let tower = Drawing::new(TOWER.iter().map(|(c, s)| (*c, *c, *s)));
        for y in 0..high {
            for x in 0..round(200. / size) {
                let tower = tower.near(x as f64 * size, y as f64 * size, size);
                let cell = most(x as f64 * size, y as f64 * size, size, |x, y| tower.at(x, y).map_or(0, |c| c.0));
                let (px, py) = (round(mid(0.29) - 100. / size) + x, round(level) - high + y);
                if cell != 0 {
                    let mist = smooth(0.62, 1., y as f64 / high as f64);
                    stage.set(px, py, if mist > dither(px, py) { MIST + 1 } else { cell });
                }
            }
        }

        // The snow, in long waves that the wind made. Behind the blade it is blown off blue ice, or the pale steel is lost in it.
        for y in round(level)..h {
            let near = (y as f64 - level) / (h as f64 - level);
            for x in 0..w {
                let (px, py) = (x as f64, y as f64);
                let (long, thick) = (34. + near * 60., 3. + near * 12.);
                let wave = fractal(px / long, (py + px * 0.05) / thick) - 0.5;
                let away = ((px - mid(0.)) / unit / 0.3).hypot((py - stand + floor * 0.12) / floor / 0.12);
                let bare = smooth(1.25, 0.55, away + wave * 1.5);
                let v = 0.2 + wave * 1.1 + near * 0.06 + ((px - mid(0.)) / unit).abs() * 0.2;
                let ice = 0.66 + (noise(px / 40., (py + px * 0.1) / 3.) - 0.5) * 0.36;
                stage.set(x, y, SNOW + shade(mix(v, ice, bare), 6, x, y));
            }
        }

        // Cliffs of ice, two rows of them, open in the middle.
        for (cell, seed, gap, down, high, face) in [(FAR, 3., 0.05, 0.035, 0.15, 11.), (CLIFF, 8., 0.25, 0.1, 0.27, 19.)] {
            let face = face * floor / 294.;
            for x in 0..w {
                let px = x as f64;
                let away = (px - mid(0.)).abs() / unit;
                let block = (px / face + noise(px / 17., seed) * 1.2).floor();
                // Blocks of many sizes, higher to the sides.
                let rise = smooth(gap, gap + 0.24, away) * (0.55 + 0.45 * noise(px / unit * 9., seed)) + (hash(block, seed) - 0.5) * 0.16 * smooth(gap, gap + 0.08, away);
                let foot = level + floor * (down + 0.012 * noise(px / 14., seed + 2.));
                let top = foot - rise * high * floor;
                if away < gap || rise <= 0.08 {
                    continue;
                }
                let cap = (0.012 + 0.03 * noise(px / 6., seed + 5.)) * floor * rise.min(1.);
                for y in round(top)..=round(foot) {
                    let (py, k) = (y as f64, (y as f64 - top) / (foot - top));
                    // Prisms, each with a side in the light and one in the shade, and breaks across them.
                    let at = (px + (py - top) * 0.13) / face + noise(px / 17., seed) * 1.2;
                    let (prism, t) = (at.floor(), at.fract());
                    let broken = hash(prism, ((py + t * 9.) / face * 0.8 + hash(prism, seed) * 3.).floor()) - 0.5;
                    let v = if t < 0.08 { 0. } else if t < 0.3 + hash(prism, seed + 1.) * 0.4 { 0.26 } else { 0.6 } + broken * 0.4 + k * 0.1;
                    // At its foot there is snow again.
                    let drift = foot - top < floor * 0.035 || k > 0.86 + (noise(px / 7., seed + 9.) - 0.5) * 0.2;
                    stage.set(x, y, if py < top + cap || drift { cell } else { cell + 1 + shade(v, 4, x, y) });
                }
            }
        }
        // Shards that lean, in groups; the nearest stand in the corners, and leave the sword its room on a narrow screen.
        let grown = floor.min(unit * 0.62);
        for (x, down, high, half, lean) in [
            (-0.2, -0.13, 0.1, 0.014, 0.05), (-0.225, -0.125, 0.15, 0.02, -0.03), (0.2, -0.13, 0.13, 0.018, 0.05), (0.222, -0.12, 0.09, 0.016, 0.07),
            (-0.4, -0.02, 0.36, 0.045, 0.16), (-0.44, 0., 0.24, 0.05, 0.03), (-0.345, 0.0, 0.16, 0.03, 0.1), (0.4, 0., 0.27, 0.042, -0.12), (0.445, 0.01, 0.4, 0.055, -0.08), (0.355, 0.015, 0.13, 0.026, -0.08),
        ] {
            let at = (mid(x), stand + down * floor);
            shard(&mut stage, at, high * grown, half * grown, lean * grown, if down < -0.1 { FAR } else { CLIFF });
            // Snow that the wind left at its foot.
            let half = round(half * grown * 1.9);
            for i in -half..=half {
                let up = (1. - (i as f64 / half as f64).powi(2)) * half as f64 * 0.34 + noise(i as f64 / 4., x * 40.) * 2.;
                for y in round(at.1 - up)..=round(at.1 + up * 0.35) {
                    let v = 0.1 + (y as f64 - at.1 + up) / up.max(1.) * 0.25 + i as f64 / half as f64 * 0.22;
                    stage.set(round(at.0) + i, y, SNOW + shade(v, 6, round(at.0) + i, y));
                }
            }
        }

        // The mound.
        let half = floor * 0.36;
        for x in round(mid(0.) - half)..=round(mid(0.) + half) {
            let u = (x as f64 - mid(0.)) / half;
            let round_off = (1. - u * u).max(0.);
            let up = round_off.powf(1.4) * floor * 0.05 + (noise(x as f64 / 7., 4.) - 0.5) * 3. * round_off;
            for y in round(stand + floor * 0.05 - up)..=round(stand + floor * 0.06 + round_off * floor * 0.03) {
                let k = (y as f64 - stand) / floor / 0.09;
                let v = 0.16 + u * 0.3 + k * 0.2 + (fractal(x as f64 / 11., y as f64 / 3.) - 0.5) * 0.7;
                // It goes over into the snow about it.
                if dither(x, y) < round_off * 2.4 {
                    stage.set(x, y, SNOW + shade(v, 6, x, y));
                }
            }
        }
        // Slabs before it, like steps.
        for (i, (from, to, down)) in [(-0.2, 0.03, 0.066), (0.045, 0.215, 0.07), (-0.27, -0.1, 0.122), (-0.085, 0.29, 0.118), (-0.33, 0.1, 0.174), (0.12, 0.35, 0.178)].into_iter().enumerate() {
            slab(&mut stage, (mid(0.) + from * floor.min(unit * 1.3), mid(0.) + to * floor.min(unit * 1.3)), stand + down * floor, floor * 0.022, floor * 0.034, i as f64 * 3. + 1.);
        }

        // The sword in its ice.
        let size = (SUNK - TOP) / tall;
        let parts = |parts: &'static [(u8, Shape)]| Drawing::new(parts.iter().map(|(c, s)| (*c, *c, *s)));
        let (blade, behind, before, side) = (parts(&BLADE), parts(&BEHIND), parts(&BEFORE), Drawing::new(HALF.iter().copied()));
        let ice = |ice: &Drawing, x: f64, y: f64| ice.at(x, y).map_or(0, |c| c.0);
        let half = round(262. / size);
        let place = |x: f64, y: f64| (foot.0 + round((x - MIDDLE) / size), foot.1 - round(tall) + round((y - TOP) / size - 0.5));
        for y in 0..round((1350. - TOP) / size) {
            for x in -half..=half {
                let (px, py) = (MIDDLE + (x as f64 - 0.5) * size, TOP + y as f64 * size);
                // The half is seen in a mirror to the right of the middle.
                let mirrored = if x > 0 { 2. * MIDDLE - px - size } else { px };
                let (blade, side) = (blade.near(px, py, size), side.near(mirrored, py, size));
                let look = |f: &dyn Fn(f64, f64) -> u8| most(px, py, size, f);
                let mut cell = if py > 1150. { look(&|x, y| ice(&before, x, y)) } else { 0 };
                if cell == 0 {
                    cell = look(&|x, y| sword(&blade, &side, x, y));
                }
                if cell == 0 && py > 1150. {
                    cell = look(&|x, y| ice(&behind, x, y));
                }
                if cell != 0 {
                    stage.set(foot.0 + x, foot.1 - round(tall) + y, cell);
                }
            }
        }
        // Snow has blown up against the ice.
        let half = round(tall * 0.24);
        for i in -half..=half {
            let u = i as f64 / half as f64;
            let up = tall * (0.004 + 0.045 * noise(i as f64 / tall * 19., 7.) + 0.04 * smooth(0.4, 0.62, u.abs()));
            for y in round(stand + tall * 0.08 - up)..=round(stand + tall * 0.095) {
                let k = (y as f64 - stand - tall * 0.08 + up) / tall;
                stage.set(foot.0 + i, y, SNOW + shade(0.08 + k * 2.6 + u * 0.12, 6, foot.0 + i, y));
            }
        }
        let sword = (0..stage.back.len()).filter(|i| stage.back[*i] >= IRON).collect();

        // The runes are too small to be measured: marks of whole pixels, in their places on the band.
        let mut runes = vec![];
        let mut mark = |(x, y): (i32, i32), n: u8| if x >= 0 && x < w && y >= 0 && y < h { runes.push(((y * w + x) as usize, n)) };
        let dot = round(tall / 165.).max(1);
        for (n, rows) in RUNES.iter().enumerate() {
            let (x, y) = place(MIDDLE + 1., 952. + n as f64 * 35.);
            for i in 0..9 * dot * dot {
                let (i, j) = (i % (3 * dot), i / (3 * dot));
                // On a small picture only a row of each is left.
                let on = if tall < 110. { j == 1 && (i + n as i32) % 3 != 0 } else { rows[(j / dot) as usize] >> (i / dot) & 1 == 1 };
                if on {
                    mark((x + i - (3 * dot - 1) / 2, y + j - (3 * dot - 1) / 2), n as u8);
                }
            }
        }
        for (x, y) in [(496., 652.), (504., 660.), (512., 668.)] {
            for x in [x, 2. * MIDDLE - x] {
                mark(place(x, y), 7);
            }
        }
        let dust = [
            Dust::new(w, round(level + floor * 0.04), round(floor * 0.2), (60., 5.), 26.),
            Dust::new(w, round(stand + floor * 0.03), round(floor * 0.24), (90., 8.), 44.),
        ];
        Frost { stage, clouds: streaks(), dust, sword, runes, foot, tall, floor }
    }
}

impl Scene for Frost {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    fn tick(&mut self, h: f64, dt: f64) {
        self.stage.begin(h, dt);
        let Stage { canvas, back, lut, now, night, lamps, horizon, .. } = &mut self.stage;
        let (now, night, lamps, horizon) = (*now, *night, *lamps, *horizon);
        let (wide, floor, tall) = (canvas.width as f64, self.floor, self.tall);
        let (x, y) = (self.foot.0 as f64, self.foot.1 as f64);

        // So far north the sun stays low, and always to the left.
        let part = (h - 6.2) / 14.;
        if (0. ..=1.).contains(&part) {
            let up = (part * PI).sin();
            canvas.disc(back, Disc {
                x: round(wide * mix(0.12, 0.38, part)), y: round(horizon as f64 * (1. - up * 0.62)), r: round(floor * 0.03),
                colour: pack(mix3([255., 226., 190.], [255., 255., 248.], up)), reach: round(floor * 0.3),
                halo: mix3([200., 110., 70.], [120., 110., 90.], up), power: 0.7, rings: None, crescent: false,
            });
        }
        canvas.drift(&self.clouds, back, horizon, now, [lut[CLOUD as usize + 4], lut[CLOUD as usize + 1]]);
        aurora(canvas, back, horizon as f64, now, night);

        // Snow far off is small and slow.
        let k = floor / 294.;
        let flake = lut[SNOW as usize].to_le_bytes();
        let flake = pack(mix3([flake[0], flake[1], flake[2]].map(f64::from), [120., 164., 214.], night));
        for i in 0..round(wide * floor / 700.) {
            let n = i as f64;
            let speed = (22. + hash(n, 42.) * 16.) * k;
            let px = (hash(n, 40.) * (wide + 20.) + now * speed) % (wide + 20.) - 10.;
            let py = (hash(n, 41.) * floor + now * speed * 0.3 + (now * 0.9 + n).sin() * 2.) % floor;
            canvas.put(px, py, flake);
            if i % 3 != 0 {
                canvas.put(px - 1., py - (i % 2) as f64, flake);
            }
        }

        // Light of the runes on the ice and the snow.
        let breath = 0.85 + 0.15 * (now * 0.8).sin();
        canvas.glow(x, y - tall * 0.2, round(tall * 0.5), [20., 90., 150.], (0.1 + 0.5 * lamps) * breath);
        canvas.glow(x, y + tall * 0.05, round(tall * 0.42), [30., 120., 170.], 0.55 * lamps * breath);
        let blown = mix3([64., 52., 44.], [16., 34., 52.], night);
        self.dust[0].draw(canvas, now, blown);
        for i in &self.sword {
            canvas.pixels[*i] = lut[back[*i] as usize];
        }
        // One after another they come and go; the eyes hardly do.
        let (faint, bright) = (lut[RUNE as usize].to_le_bytes(), lut[RUNE as usize + 1].to_le_bytes());
        let light: [f64; 8] = std::array::from_fn(|n| if n == 7 { 0.8 + 0.2 * (now * 0.8).sin() } else { 0.5 + 0.5 * (now * 1.1 - n as f64 * 0.75).sin() });
        for (i, n) in &self.runes {
            let v = light[*n as usize];
            canvas.pixels[*i] = pack(std::array::from_fn(|j| mix(faint[j] as f64, bright[j] as f64, v)));
            if lamps > 0. {
                let (px, py) = (*i as i32 % canvas.width, *i as i32 / canvas.width);
                canvas.glow(px as f64, py as f64, round(tall * 0.03).max(2), [16., 60., 84.], v * lamps * 0.5);
            }
        }

        self.dust[1].draw(canvas, now, blown);
        // A soul torn loose circles the blade, the way Frostmourne takes them.
        let turn = now * 0.55;
        let (sx, sy) = (x + turn.cos() * tall * 0.34, y - tall * 0.5 + turn.sin() * tall * 0.16);
        canvas.glow(sx, sy, round(tall * 0.12).max(6), [90., 200., 240.], 0.85 + 0.2 * (now * 1.4).sin());
        let soul = lut[(RUNE + 1) as usize];
        let mist = pack([180., 230., 255.]);
        for (i, j) in [(0., 0.), (1., 0.), (-1., 0.), (0., 1.), (0., -1.), (1., 1.), (-1., 1.), (0., 2.), (0., -2.), (2., 0.), (-2., 0.)] {
            canvas.put(sx + i, sy + j, if i.abs() + j.abs() < 1.5 { soul } else { mist });
        }
        // Snow close by is long and fast.
        for i in 0..round(wide / 9.) {
            let n = i as f64;
            let speed = (90. + hash(n, 46.) * 70.) * k;
            let px = (hash(n, 44.) * (wide + 40.) + now * speed) % (wide + 40.) - 20.;
            let py = (hash(n, 45.) * canvas.height as f64 + now * speed * 0.22) % canvas.height as f64;
            for j in 0..2 + (hash(n, 47.) * 3.) as i32 {
                canvas.put(px - j as f64, py - j as f64 * 0.25, flake);
            }
        }
    }
}

/// Curtains of light over the mountains, in slow folds.
fn aurora(canvas: &mut Canvas, back: &[u8], horizon: f64, now: f64, night: f64) {
    if night < 0.02 {
        return;
    }
    for (n, base, high, colour) in [(0., 0.46, 0.4, [30., 190., 120.]), (1., 0.68, 0.34, [20., 150., 170.])] {
        for x in 0..canvas.width {
            // The same folds on every screen: as wide as the sky is high.
            let u = x as f64 / horizon + n * 4.;
            let fold = (u * 1.7 + now * 0.05 + n).sin() * 0.11 + (u * 4.1 - now * 0.08).sin() * 0.05 + (u * 9. + now * 0.13).sin() * 0.014;
            let ray = noise(u * 22. + now * 0.12, n) * 0.45 + noise(u * 3. - now * 0.06, n + 5.) * 0.75;
            let (end, tall) = ((base + fold) * horizon, high * horizon * (0.55 + ray * 0.6));
            for y in round(end - tall).max(0)..round(end).min(canvas.height) {
                let at = (y * canvas.width + x) as usize;
                if !is_sky(back, at) {
                    continue;
                }
                // Sharp below, and lost above.
                let k = (end - y as f64) / tall;
                let v = smooth(0., 0.1, k) * (1. - k).powi(2) * ray;
                let step = (v * 7. + dither(x, y)).floor() / 7. * night;
                if step > 0. {
                    let c = mix3(colour, [70., 60., 170.], k);
                    canvas.add(at, c.map(|c| c * step));
                }
            }
        }
    }
}
