//! Photos and diagrams for the drawer. All come from Wikimedia Commons and are
//! public domain or Creative Commons licensed; each carries its credit and licence.
//! Files are resized WebP copies in docs/img/.

pub struct Photo {
    pub src: &'static str,
    pub w: u32,
    pub h: u32,
    pub caption: &'static str,
    pub author: &'static str,
    pub licence: &'static str,
    pub licence_url: &'static str,
    pub page: &'static str,
    /// Diagrams get a white backing so they stay readable in dark mode.
    pub diagram: bool,
}

pub fn for_node(id: &str) -> Option<&'static Photo> {
    PHOTOS.iter().find(|(k, _)| *k == id).map(|(_, p)| p)
}

static PHOTOS: &[(&str, Photo)] = &[
    ("nollet", Photo { src: "img/nollet.webp", w: 480, h: 578, caption: "Abbé Nollet, pastel by Maurice-Quentin de La Tour (1753)", author: "Maurice Quentin de La Tour", licence: "Public domain", licence_url: "", page: "https://commons.wikimedia.org/wiki/File:Maurice-Quentin_de_La_Tour_-_Abb%C3%A9_Nollet_-_HUW_5_-_Bavarian_State_Painting_Collections.jpg", diagram: false }),
    ("graham-dialysis", Photo { src: "img/graham.webp", w: 480, h: 640, caption: "Thomas Graham, who named dialysis", author: "", licence: "Public domain", licence_url: "", page: "https://commons.wikimedia.org/wiki/File:Thomas_Graham.jpg", diagram: false }),
    ("graham-gas", Photo { src: "img/graham.webp", w: 480, h: 640, caption: "Thomas Graham", author: "", licence: "Public domain", licence_url: "", page: "https://commons.wikimedia.org/wiki/File:Thomas_Graham.jpg", diagram: false }),
    ("traube", Photo { src: "img/traube.webp", w: 322, h: 448, caption: "Moritz Traube", author: "", licence: "Public domain", licence_url: "", page: "https://commons.wikimedia.org/wiki/File:Portrait_Moritz_Traube.jpg", diagram: false }),
    ("pfeffer", Photo { src: "img/pfeffer.webp", w: 480, h: 734, caption: "Wilhelm Pfeffer (1896)", author: "", licence: "Public domain", licence_url: "", page: "https://commons.wikimedia.org/wiki/File:PSM_V50_D330_Wilhem_Pfeffer_professor_of_botany_tubingen.jpg", diagram: false }),
    ("vanthoff", Photo { src: "img/vanthoff.webp", w: 480, h: 559, caption: "J. H. van ’t Hoff, photographed by Nicola Perscheid (1904)", author: "Nicola Perscheid", licence: "Public domain", licence_url: "", page: "https://commons.wikimedia.org/wiki/File:Jacobus_van_%27t_Hoff_by_Perscheid_1904.jpg", diagram: false }),
    ("donnan", Photo { src: "img/donnan.webp", w: 263, h: 369, caption: "Frederick G. Donnan", author: "", licence: "Public domain", licence_url: "", page: "https://commons.wikimedia.org/wiki/File:Donnan_FG.jpg", diagram: false }),
    ("zsigmondy", Photo { src: "img/zsigmondy.webp", w: 280, h: 396, caption: "Richard Zsigmondy", author: "Walter Gircke", licence: "Public domain", licence_url: "", page: "https://commons.wikimedia.org/wiki/File:Richard_Adolf_Zsigmondy.jpg", diagram: false }),
    ("fick", Photo { src: "img/fick.webp", w: 480, h: 628, caption: "Adolf Fick", author: "Anton Klamroth, gestorben 11. Feb. 1929", licence: "Public domain", licence_url: "", page: "https://commons.wikimedia.org/wiki/File:Adolf_Fick_8bit_korr_klein1.jpg", diagram: false }),
    ("nernst-planck", Photo { src: "img/nernst.webp", w: 480, h: 639, caption: "Walther Nernst", author: "", licence: "Public domain", licence_url: "", page: "https://commons.wikimedia.org/wiki/File:Walther_Nernst_1900s.jpg", diagram: false }),
    ("kedem", Photo { src: "img/katchalsky.webp", w: 480, h: 595, caption: "Aharon Katchalsky (Katzir), co-author of the 1958 theory", author: "Weizmann Institute", licence: "CC BY-SA 3.0", licence_url: "https://creativecommons.org/licenses/by-sa/3.0", page: "https://commons.wikimedia.org/wiki/File:Aharon_Katzir.jpg", diagram: false }),
    ("hollow-fibre", Photo { src: "img/hollow.webp", w: 480, h: 278, caption: "How a hollow-fibre module is built: thousands of fibres inside one shell", author: "Max.Herro", licence: "CC BY-SA 4.0", licence_url: "https://creativecommons.org/licenses/by-sa/4.0", page: "https://commons.wikimedia.org/wiki/File:Hollow_Fiber_membrane_schematic.png", diagram: true }),
    ("gorter", Photo { src: "img/bilayer.webp", w: 300, h: 195, caption: "Cross-section of a lipid bilayer", author: "Bensaccount", licence: "Public domain", licence_url: "", page: "https://commons.wikimedia.org/wiki/File:Lipid_bilayer_section.gif", diagram: true }),
    ("fluid-mosaic", Photo { src: "img/fluid.webp", w: 480, h: 198, caption: "The cell membrane as a fluid mosaic of lipids and proteins", author: "Mariana Ruiz", licence: "Public domain", licence_url: "", page: "https://commons.wikimedia.org/wiki/File:Cell_membrane_detailed_diagram_en.svg", diagram: true }),
    ("patch-clamp", Photo { src: "img/patch.webp", w: 480, h: 360, caption: "A patch-clamp pipette sealed onto a cell", author: "Vlad75 at English Wikipedia", licence: "Public domain", licence_url: "", page: "https://commons.wikimedia.org/wiki/File:Patchclamp_Spheroplast1.jpg", diagram: false }),
    ("aquaporin", Photo { src: "img/aquaporin.webp", w: 480, h: 449, caption: "An aquaporin water channel sitting in the membrane (side view)", author: "Vossman", licence: "CC BY-SA 3.0", licence_url: "https://creativecommons.org/licenses/by-sa/3.0", page: "https://commons.wikimedia.org/wiki/File:Aquaporin-Sideview.png", diagram: true }),
    ("kcsa", Photo { src: "img/mackinnon.webp", w: 480, h: 625, caption: "Roderick MacKinnon", author: "PotassiumChannel", licence: "CC BY-SA 3.0", licence_url: "https://creativecommons.org/licenses/by-sa/3.0", page: "https://commons.wikimedia.org/wiki/File:Roderick_MacKinnon,_M.D._(cropped).jpg", diagram: false }),
    ("hf-dialyser", Photo { src: "img/dialysis.webp", w: 480, h: 684, caption: "A modern hemodialysis machine", author: "", licence: "CC BY-SA 3.0", licence_url: "http://creativecommons.org/licenses/by-sa/3.0/", page: "https://commons.wikimedia.org/wiki/File:Hemodialysismachine.jpg", diagram: false }),
    ("k25", Photo { src: "img/k25.webp", w: 480, h: 305, caption: "The K-25 gaseous-diffusion plant at Oak Ridge", author: "ENERGY.GOV", licence: "Public domain", licence_url: "", page: "https://commons.wikimedia.org/wiki/File:K-25_(7609929206).jpg", diagram: false }),
    ("nafion", Photo { src: "img/nafion.webp", w: 480, h: 208, caption: "The chemical structure of Nafion", author: "Roland1952", licence: "Public domain", licence_url: "", page: "https://commons.wikimedia.org/wiki/File:Nafion2.svg", diagram: true }),
    ("pemfc", Photo { src: "img/pemfc.webp", w: 480, h: 509, caption: "How a proton-exchange membrane fuel cell works", author: "Mattuci", licence: "CC0", licence_url: "http://creativecommons.org/publicdomain/zero/1.0/deed.en", page: "https://commons.wikimedia.org/wiki/File:Proton_Exchange_Fuel_Cell_Diagram.svg", diagram: true }),
    ("vrfb", Photo { src: "img/vrfb.webp", w: 480, h: 270, caption: "A 1 MW / 4 MWh vanadium flow battery in Pullman, Washington", author: "UniEnergy Technologies", licence: "CC BY-SA 4.0", licence_url: "https://creativecommons.org/licenses/by-sa/4.0", page: "https://commons.wikimedia.org/wiki/File:1_MW_4_MWh_Turner_Energy_Storage_Project_in_Pullman,_WA.jpg", diagram: false }),
    ("go", Photo { src: "img/geim.webp", w: 480, h: 638, caption: "Andre Geim, whose group made the graphene-oxide membranes", author: "Bengt Oberger", licence: "CC BY-SA 4.0", licence_url: "https://creativecommons.org/licenses/by-sa/4.0", page: "https://commons.wikimedia.org/wiki/File:Andre_Geim_10.jpg", diagram: false }),
    ("mof-nobel", Photo { src: "img/mof.webp", w: 480, h: 341, caption: "Building the metal–organic framework MIL-101 from metal clusters and organic linkers", author: "Mei Gui Vanessa Weeet et al.", licence: "CC BY 4.0", licence_url: "https://creativecommons.org/licenses/by/4.0", page: "https://commons.wikimedia.org/wiki/File:MIL101_synthesis.png", diagram: true }),
];
