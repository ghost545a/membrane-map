//! All the content of the map: ten fields of membrane science and the
//! discoveries inside each one. Dates and names were checked against the
//! sources linked on every node (DOIs, Nobel pages, encyclopaedia entries and,
//! for 2023–2026 items, the original announcements).

pub struct Field {
    pub id: &'static str,
    pub title: &'static str,
    /// One-line subtitle shown under the field name on the map.
    pub tagline: &'static str,
    pub overview: &'static str,
    pub driving_force: &'static str,
    pub applications: &'static str,
    /// Typical figures and materials, each with its own source.
    pub numbers: &'static [Number],
    /// Hue (0–360) used to tint this branch.
    pub hue: u16,
    pub nodes: &'static [Node],
}

pub struct Number {
    pub label: &'static str,
    pub value: &'static str,
    /// Name and link of the source.
    pub source: &'static str,
    pub url: &'static str,
}

const fn num(label: &'static str, value: &'static str, source: &'static str, url: &'static str) -> Number {
    Number { label, value, source, url }
}

pub struct Node {
    pub id: &'static str,
    pub title: &'static str,
    /// Year as displayed (may be a range or "1920s").
    pub year: &'static str,
    /// Year used for sorting.
    pub y: u16,
    pub people: &'static str,
    pub summary: &'static str,
    /// "Why it matters" — filled for landmarks and recent breakthroughs.
    pub why: &'static str,
    pub landmark: bool,
    pub recent: bool,
    /// Linked to the author's reverse-electrodialysis (RED) project.
    pub red: bool,
    /// Full reference of the primary paper (or the named source when there is no paper).
    pub cite: &'static str,
    /// DOI of `cite`, empty when the source has none.
    pub doi: &'static str,
    /// Further sources: (label, url).
    pub more: &'static [(&'static str, &'static str)],
}

const N: Node = Node {
    id: "",
    title: "",
    year: "",
    y: 0,
    people: "",
    summary: "",
    why: "",
    landmark: false,
    recent: false,
    red: false,
    cite: "",
    doi: "",
    more: &[],
};

pub const ROOT_TITLE: &str = "Membrane Science & Technology";
pub const ROOT_TEXT: &str = "A membrane is a thin barrier that lets some things pass and holds others back. \
That one idea links the cells in your body, the dialysis machine in a hospital, the desalination plant that \
supplies a city, and the power plant that makes electricity from the meeting of river and sea water. \
Follow the spine from the 18th-century discovery of osmosis down to the breakthroughs of 2025 and 2026.";

pub static FIELDS: &[Field] = &[
    // 1 ─────────────────────────────────────────────────────────────────
    Field {
        id: "foundations",
        title: "Foundations & history",
        tagline: "Osmosis, dialysis and the first artificial membranes",
        overview: "Before membranes were a technology they were a puzzle: why does water move through a pig's \
bladder, and what pressure does it build? Between 1748 and the 1920s scientists found osmosis, named dialysis, \
made the first synthetic membranes, measured osmotic pressure and gave it a law. Every later field rests on this work.",
        driving_force: "Differences in concentration (chemical potential) across a semi-permeable barrier.",
        applications: "The theory behind every membrane process; laboratory filtration.",
        numbers: &[
            num("Osmotic pressure of seawater", "About 27 bar", "Wikipedia: Reverse osmosis", "https://en.wikipedia.org/wiki/Reverse_osmosis"),
        ],
        hue: 32,
        nodes: &[
            Node { id: "nollet", title: "Osmosis discovered", year: "1748", y: 1748,
                people: "Jean-Antoine Nollet",
                summary: "Nollet sealed wine in a vessel with a pig's bladder and placed it in water. Water moved \
in through the bladder until the membrane bulged and burst. It was the first recorded observation of osmosis: \
solvent flowing through a membrane towards the more concentrated side.",
                why: "It showed that a membrane can sort molecules, letting water through while holding other things \
back. Desalination, dialysis and osmotic power all exploit that one effect.",
                landmark: true, cite: "J.-A. Nollet, “Recherches sur les causes du bouillonnement des liquides”, Mémoires de l’Académie Royale des Sciences, Paris (1748)", doi: "", more: &[("Wikipedia: Jean-Antoine Nollet", "https://en.wikipedia.org/wiki/Jean-Antoine_Nollet")], ..N },
            Node { id: "graham-dialysis", title: "Dialysis named", year: "1861", y: 1861,
                people: "Thomas Graham",
                summary: "Graham separated crystalloids such as salt from colloids such as gum by letting the small \
molecules diffuse through parchment paper. He called the process dialysis, and the same principle later cleaned \
the blood of kidney patients.",
                cite: "T. Graham, “Liquid diffusion applied to analysis”, Philosophical Transactions of the Royal Society (1861)", doi: "10.1098/rstl.1861.0011", more: &[], ..N },
            Node { id: "traube", title: "First synthetic membrane", year: "1867", y: 1867,
                people: "Moritz Traube",
                summary: "Traube precipitated copper ferrocyanide into a thin film that let water pass but blocked \
dissolved sugar. It was the first man-made semi-permeable membrane, and it made accurate osmotic measurements possible.",
                cite: "M. Traube, “Experimente zur Theorie der Zellenbildung und Endosmose”, Archiv für Anatomie, Physiologie und wissenschaftliche Medicin (1867)", doi: "", more: &[("Wikipedia: Moritz Traube", "https://en.wikipedia.org/wiki/Moritz_Traube")], ..N },
            Node { id: "pfeffer", title: "Osmotic pressure measured", year: "1877", y: 1877,
                people: "Wilhelm Pfeffer",
                summary: "Pfeffer deposited Traube's membrane inside porous porcelain pots so it could withstand pressure. \
He showed that osmotic pressure rises in proportion to concentration and to temperature.",
                cite: "W. Pfeffer, Osmotische Untersuchungen: Studien zur Zellmechanik (book, Leipzig, 1877)", doi: "", more: &[("Scan of the 2nd edition (1921), Biodiversity Heritage Library", "https://doi.org/10.5962/bhl.title.1653")], ..N },
            Node { id: "vanthoff", title: "Law of osmotic pressure", year: "1887", y: 1887,
                people: "Jacobus H. van 't Hoff",
                summary: "Working from Pfeffer's data, van 't Hoff showed that a dilute solution behaves like a gas: \
osmotic pressure π = cRT. In 1901 he received the first Nobel Prize in Chemistry, partly for this work.",
                why: "π = cRT is still the first equation of membrane engineering. It sets the minimum pressure a \
reverse-osmosis plant must apply, and the maximum energy an osmotic power plant can extract.",
                landmark: true, cite: "J. H. van ’t Hoff, “Die Rolle des osmotischen Druckes in der Analogie zwischen Lösungen und Gasen”, Zeitschrift für Physikalische Chemie (1887)", doi: "10.1515/zpch-1887-0151", more: &[("NobelPrize.org: van ’t Hoff, Chemistry 1901", "https://www.nobelprize.org/prizes/chemistry/1901/hoff/facts/")], ..N },
            Node { id: "ultrafiltration", title: "Ultrafiltration named", year: "1907", y: 1907,
                people: "Heinrich Bechhold",
                summary: "Bechhold filtered colloids through thin gel-like membranes and gave the method its name, ultrafiltration. It \
let researchers separate particles far too small for ordinary filter paper.",
                cite: "H. Bechhold, “Kolloidstudien mit der Filtrationsmethode”, Zeitschrift für Physikalische Chemie (1907)", doi: "10.1515/zpch-1907-0113", more: &[("History of Medicine: Bechhold’s ultrafiltration", "https://historyofmedicine.com/id/3285")], ..N },
            Node { id: "donnan", title: "Donnan equilibrium", year: "1911", y: 1911,
                people: "Frederick G. Donnan",
                summary: "Donnan described how fixed charges on one side of a membrane distribute the mobile ions \
unequally. Donnan exclusion is the reason charged ion-exchange membranes keep co-ions out.",
                cite: "F. G. Donnan, “Theorie der Membrangleichgewichte und Membranpotentiale bei Vorhandensein von nicht dialysierenden Elektrolyten”, Zeitschrift für Elektrochemie (1911)", doi: "10.1002/bbpc.19110171405", more: &[], ..N },
            Node { id: "zsigmondy", title: "Commercial membrane filters", year: "1918–1927", y: 1918,
                people: "Richard Zsigmondy; Sartorius",
                summary: "Zsigmondy developed nitrocellulose membrane filters with controlled pore sizes, and in 1927 \
the German company Sartorius began producing them commercially. These were the first microfiltration membranes, \
used to filter bacteria in laboratories.",
                cite: "R. Zsigmondy, W. Bachmann, “Über neue Filter”, Zeitschrift für anorganische und allgemeine Chemie (1918)", doi: "10.1002/zaac.19181030107", more: &[], ..N },
        ],
    },
    // 2 ─────────────────────────────────────────────────────────────────
    Field {
        id: "theory",
        title: "Transport theory",
        tagline: "How molecules and ions actually cross a membrane",
        overview: "Engineers need numbers, not just observations. Transport theory turns a membrane into equations: \
how fast water and salt move, how ions carry current, and why a better membrane is often a thinner one. Models from \
1855 are still in daily use, and the basic mechanism of reverse osmosis was being argued about again in the 2020s.",
        driving_force: "Gradients of concentration, pressure and electrical potential.",
        applications: "Membrane design, process simulation and plant scale-up.",
        numbers: &[
            num("Least possible energy to desalinate seawater, turning half of it into fresh water", "About 1 kWh per m³ of fresh water", "Physics Today (2015)", "https://aip.brightspotcdn.com/PTO.v68.i6.66_1.online.pdf"),
            num("Voltage from a tenfold proton difference across a membrane (one pH unit)", "About 60 mV", "Cell Biology by the Numbers", "https://book.bionumbers.org/what-is-the-electric-potential-difference-across-membranes/"),
        ],
        hue: 260,
        nodes: &[
            Node { id: "fick", title: "Fick's laws of diffusion", year: "1855", y: 1855,
                people: "Adolf Fick",
                summary: "Diffusive flux is proportional to the concentration gradient, J = −D dc/dx. Diffusion \
coefficients through membranes, including the D measured in diffusion-cell experiments, are defined by this law.",
                red: true, cite: "A. Fick, “Ueber Diffusion”, Annalen der Physik (1855)", doi: "10.1002/andp.18551700105", more: &[], ..N },
            Node { id: "nernst-planck", title: "Nernst–Planck equation", year: "1888–1890", y: 1889,
                people: "Walther Nernst; Max Planck",
                summary: "This equation extends Fick's law to charged particles by adding migration in an electric \
field. It is the backbone of models for electrodialysis, reverse electrodialysis and nanofluidic channels.",
                red: true, cite: "W. Nernst, “Zur Kinetik der in Lösung befindlichen Körper”, Zeitschrift für Physikalische Chemie (1888)", doi: "10.1515/zpch-1888-0174", more: &[("M. Planck, “Ueber die Erregung von Electricität und Wärme in Electrolyten”, Annalen der Physik (1890)", "https://doi.org/10.1002/andp.18902750202")], ..N },
            Node { id: "tms", title: "Teorell–Meyer–Sievers theory", year: "1935–1936", y: 1935,
                people: "Torsten Teorell; Kurt H. Meyer; J.-F. Sievers",
                summary: "TMS theory combines Donnan equilibrium at the surfaces with Nernst–Planck transport inside \
a charged membrane. It explains membrane potential and how selectivity falls as the solution gets saltier.",
                red: true, cite: "T. Teorell, “An attempt to formulate a quantitative theory of membrane permeability”, Proc. Soc. Exp. Biol. Med. (1935)", doi: "10.3181/00379727-33-8339c", more: &[("K. H. Meyer, J.-F. Sievers, “La perméabilité des membranes I. Théorie de la perméabilité ionique”, Helvetica Chimica Acta (1936)", "https://doi.org/10.1002/hlca.19360190199")], ..N },
            Node { id: "kedem", title: "Irreversible thermodynamics of membranes", year: "1958", y: 1958,
                people: "Ora Kedem; Aharon Katchalsky",
                summary: "Kedem and Katchalsky described membrane transport with three coefficients, including the \
reflection coefficient σ, which measures how well a membrane rejects a solute. Spiegler and Kedem extended the \
framework in 1966, and it is still used for nanofiltration.",
                cite: "O. Kedem, A. Katchalsky, “Thermodynamic analysis of the permeability of biological membranes to non-electrolytes”, Biochimica et Biophysica Acta (1958)", doi: "10.1016/0006-3002(58)90330-5", more: &[("K. S. Spiegler, O. Kedem, “Thermodynamics of hyperfiltration (reverse osmosis): criteria for efficient membranes”, Desalination (1966)", "https://doi.org/10.1016/s0011-9164(00)80018-1")], ..N },
            Node { id: "sd", title: "Solution–diffusion model", year: "1965", y: 1965,
                people: "H. K. Lonsdale; U. Merten; R. L. Riley",
                summary: "In this model water and salt dissolve into a dense polymer and diffuse across it, each \
driven by its own concentration gradient. It predicts that water flux rises with pressure while salt flux does not, \
which is why reverse osmosis works.",
                why: "For more than 50 years this was the standard picture of reverse osmosis, forward osmosis and \
gas separation. Almost every membrane datasheet's permeability coefficients come from it.",
                landmark: true, cite: "H. K. Lonsdale, U. Merten, R. L. Riley, “Transport properties of cellulose acetate osmotic membranes”, Journal of Applied Polymer Science (1965)", doi: "10.1002/app.1965.070090413", more: &[], ..N },
            Node { id: "spiegler-kedem", title: "Spiegler–Kedem model", year: "1966", y: 1966,
                people: "K. S. Spiegler; Ora Kedem",
                summary: "A description of reverse osmosis with just three numbers for each membrane: how easily water passes, how \
easily salt passes, and how strongly the membrane reflects salt. It is still used to fit nanofiltration and \
RO data.",
                cite: "K. S. Spiegler, O. Kedem, “Thermodynamics of hyperfiltration (reverse osmosis): criteria for efficient membranes”, Desalination (1966)", doi: "10.1016/s0011-9164(00)80018-1", more: &[], ..N },
            Node { id: "cp", title: "Concentration polarization & fouling", year: "1960s–1980s", y: 1970,
                people: "Many; Hermia's blocking laws (1982)",
                summary: "Rejected solutes pile up at the membrane surface, which raises the osmotic pressure there \
and lets material deposit, block pores and form cake layers. Managing this boundary layer is the daily work of every \
membrane plant.",
                cite: "J. Hermia, “Constant pressure blocking filtration laws: application to power-law non-Newtonian fluids”, Transactions of the IChemE (1982)", doi: "", more: &[("Wikipedia: Concentration polarization", "https://en.wikipedia.org/wiki/Concentration_polarization")], ..N },
            Node { id: "angstrom-slits", title: "Ions in ångström-scale slits", year: "2017", y: 2017,
                people: "Ali Esfandiar, Radha Boya, Andre Geim et al. (Manchester)",
                summary: "By stacking atomically flat crystals, this team made slits less than a nanometre high. Ions whose water \
shell is wider than the slit still got through, only more slowly, so the shell is squeezable and not a hard \
ball.",
                cite: "A. Esfandiar, B. Radha, F. Wang et al., “Size effect in ion transport through angstrom-scale slits”, Science (2017)", doi: "10.1126/science.aan5275", more: &[], ..N },
            Node { id: "pore-flow", title: "Pore flow, not solution–diffusion?", year: "2023", y: 2023,
                people: "Li Wang, … Menachem Elimelech",
                summary: "Using molecular simulations and solvent-permeation experiments, this team argued that water \
crosses polyamide RO membranes as pressure-driven flow through tiny interconnected pores, not by a water \
concentration gradient as solution–diffusion assumes. Other researchers have published replies, and the debate is open.",
                why: "It challenges the textbook explanation of the world's most important desalination membrane. \
If it holds, new membranes will be designed by tuning pore networks and friction, not just polymer solubility.",
                recent: true, cite: "L. Wang, J. He, M. Heiranian, H. Fan, L. Song, Y. Li, M. Elimelech, “Water transport in reverse osmosis membranes is governed by pore flow, not a solution-diffusion mechanism”, Science Advances (2023)", doi: "10.1126/sciadv.adf8488", more: &[], ..N },
        ],
    },
    // 3 ─────────────────────────────────────────────────────────────────
    Field {
        id: "pressure",
        title: "Pressure-driven filtration",
        tagline: "Microfiltration, ultrafiltration, nanofiltration, reverse osmosis",
        overview: "Push water through a membrane hard enough and everything bigger than the pores stays behind. \
Microfiltration removes bacteria, ultrafiltration removes viruses and proteins, nanofiltration removes hardness \
and organics, and reverse osmosis removes the salt itself. Two inventions, the asymmetric membrane and the \
thin-film composite, made seawater desalination practical.",
        driving_force: "Hydraulic pressure, from about 1 bar (MF) to 40–82 bar (seawater RO).",
        applications: "Desalination, drinking water, wastewater reuse, dairy and juice, pharmaceuticals, ultrapure water.",
        numbers: &[
            num("Operating pressure", "MF 0.2–2 bar · UF 1–10 bar · NF 5–20 bar · RO 10–150 bar", "Christensen & Gilabert-Oriol, IWA Publishing (2024)", "https://doi.org/10.2166/9781789062977_0027"),
            num("Pressure for seawater RO", "40–82 bar", "Wikipedia: Reverse osmosis", "https://en.wikipedia.org/wiki/Reverse_osmosis"),
            num("Energy used by large, new seawater RO plants", "About 3–4 kWh per m³", "Physics Today (2015)", "https://aip.brightspotcdn.com/PTO.v68.i6.66_1.online.pdf"),
            num("Typical materials for RO and NF", "A thin polyamide film on a polysulfone or polyethersulfone support", "Wikipedia: Thin-film composite membrane", "https://en.wikipedia.org/wiki/Thin-film_composite_membrane"),
            num("Typical materials for UF", "Mostly polymers such as polysulfone, polypropylene and cellulose acetate; ceramics for hot liquids", "Wikipedia: Ultrafiltration", "https://en.wikipedia.org/wiki/Ultrafiltration"),
            num("Typical materials for MF", "Cellulose acetate, PVDF, polysulfone and polyethersulfone", "Wikipedia: Microfiltration", "https://en.wikipedia.org/wiki/Microfiltration"),
        ],
        hue: 205,
        nodes: &[
            Node { id: "reid-breton", title: "Cellulose acetate rejects salt", year: "1959", y: 1959,
                people: "Charles E. Reid; E. J. Breton (Florida)",
                summary: "Reid and Breton showed that a cellulose acetate film holds back salt while letting water through under \
pressure. The flow was too small to be practical, which is the problem Loeb and Sourirajan solved next.",
                cite: "C. E. Reid, E. J. Breton, “Water and ion flow across cellulosic membranes”, Journal of Applied Polymer Science (1959)", doi: "10.1002/app.1959.070010202", more: &[], ..N },
            Node { id: "loeb-sourirajan", title: "Asymmetric RO membrane", year: "1960", y: 1960,
                people: "Sidney Loeb; Srinivasa Sourirajan (UCLA)",
                summary: "Loeb and Sourirajan cast cellulose acetate so that a very thin dense skin formed on top of \
a thick porous support. The skin rejects salt, and because it is so thin the water flux was finally high enough \
to be useful.",
                why: "This turned reverse osmosis from a laboratory curiosity into a technology. The phase-inversion \
casting method behind it still makes most UF and MF membranes today.",
                landmark: true, cite: "S. Loeb, S. Sourirajan, “Sea water demineralization by means of an osmotic membrane”, Advances in Chemistry 38 (1963)", doi: "10.1021/ba-1963-0038.ch009", more: &[], ..N },
            Node { id: "coalinga", title: "First RO plant: Coalinga", year: "1965", y: 1965,
                people: "Sidney Loeb; UCLA",
                summary: "A small plant in Coalinga, California, desalinated brackish groundwater for the town using \
Loeb–Sourirajan membranes. It was the first municipal use of reverse osmosis.",
                cite: "J. Glater, “The early history of reverse osmosis membrane development”, Desalination (1998)", doi: "10.1016/s0011-9164(98)00122-2", more: &[("Wikipedia: Sidney Loeb", "https://en.wikipedia.org/wiki/Sidney_Loeb")], ..N },
            Node { id: "hollow-fibre", title: "Hollow-fibre modules", year: "1960s", y: 1966,
                people: "Henry Mahon (Dow); DuPont (Permasep)",
                summary: "Spinning membranes as fibres thinner than a hair packs a huge area into a small tube. Dow's \
Henry Mahon patented hollow-fibre separators in the 1960s, and DuPont's Permasep hollow-fibre RO permeators followed \
around 1970. The same format was later used for dialysers, gas separation and MF/UF.",
                cite: "H. I. Mahon (Dow Chemical), US Patent 3,228,876, hollow-fibre separation apparatus (filed 1960, granted 1966)", doi: "", more: &[("Patent US 3,228,876 (Google Patents)", "https://patents.google.com/patent/US3228876A")], ..N },
            Node { id: "cadotte", title: "Thin-film composite (FT-30)", year: "1977–1981", y: 1979,
                people: "John Cadotte (FilmTec)",
                summary: "Cadotte made an ultrathin polyamide layer by interfacial polymerization: two monomers react \
where an aqueous and an organic solution meet, directly on top of a porous polysulfone support. The FT-30 membrane \
was patented in 1981.",
                why: "Almost every RO and nanofiltration membrane sold today is a polyamide thin-film composite. \
It gave much higher salt rejection and flux than cellulose acetate, and together with energy recovery it cut the \
energy needed to desalinate seawater several times over.",
                landmark: true, cite: "J. E. Cadotte et al., “Interfacial synthesis in the preparation of reverse osmosis membranes”, Journal of Macromolecular Science A (1981)", doi: "10.1080/00222338108056764", more: &[("J. E. Cadotte, US Patent 4,277,344 (1981)", "https://patents.google.com/patent/US4277344A")], ..N },
            Node { id: "nanofiltration", title: "Nanofiltration gets its name", year: "mid-1980s", y: 1984,
                people: "Peter Eriksson (FilmTec)",
                summary: "Membranes between RO and ultrafiltration had been called “loose RO”. FilmTec's name, nanofiltration, came \
from their pore size of about one nanometre. They let most table salt pass but hold back hardness, sulfate \
and larger organics, at lower pressure than RO.",
                cite: "P. Eriksson, “Nanofiltration extends the range of membrane filtration”, Environmental Progress (1988)", doi: "10.1002/ep.3300070116", more: &[], ..N },
            Node { id: "mbr", title: "Submerged membrane bioreactor", year: "1989", y: 1989,
                people: "Kazuo Yamamoto et al.",
                summary: "Yamamoto immersed hollow-fibre membranes directly in the activated-sludge tank and pulled \
clean water out under suction. This made membrane bioreactors cheap enough for municipal wastewater.",
                cite: "K. Yamamoto et al., “Direct solid-liquid separation using hollow fiber membrane in an activated sludge aeration tank”, Water Science and Technology (1989)", doi: "10.2166/wst.1989.0209", more: &[], ..N },
            Node { id: "tfn", title: "Thin-film nanocomposite RO", year: "2007", y: 2007,
                people: "Byeong-Heon Jeong; Eric Hoek et al.",
                summary: "Tiny zeolite crystals were mixed into the polyamide layer of an RO membrane while it formed. At the highest \
loading, water passed almost twice as fast as through the same membrane without zeolite, with equal salt \
rejection.",
                cite: "B.-H. Jeong, E. M. V. Hoek et al., “Interfacial polymerization of thin film nanocomposites: a new concept for reverse osmosis membranes”, Journal of Membrane Science (2007)", doi: "10.1016/j.memsci.2007.02.025", more: &[], ..N },
            Node { id: "nanofilm", title: "Sub-10 nm polyamide nanofilms", year: "2015", y: 2015,
                people: "Santanu Karan; Zhiwei Jiang; Andrew Livingston",
                summary: "Using a sacrificial nanostrand layer, this team made polyamide separating layers under 10 nm \
thick. Solvent permeance through them was about two orders of magnitude higher than through commercial membranes.",
                cite: "S. Karan, Z. Jiang, A. G. Livingston, “Sub–10 nm polyamide nanofilms with ultrafast solvent transport for molecular separation”, Science (2015)", doi: "10.1126/science.aaa5058", more: &[], ..N },
            Node { id: "turing", title: "Turing-pattern membranes", year: "2018", y: 2018,
                people: "Zhe Tan, Lin Zhang et al. (Zhejiang)",
                summary: "Alan Turing's theory explains how two chemicals that spread at different speeds form spots and stripes. \
Slowing one monomer during polyamide formation gave membranes with such bumps and tubes, and they carried \
water better.",
                cite: "Z. Tan, S. Chen, X. Peng, L. Zhang, C. Gao, “Polyamide membranes with nanoscale Turing structures for water purification”, Science (2018)", doi: "10.1126/science.aar6308", more: &[], ..N },
            Node { id: "ro-density", title: "Mapping density inside RO films", year: "2021", y: 2021,
                people: "Tyler Culp, Manish Kumar, Enrique Gomez et al.",
                summary: "Electron microscopy gave three-dimensional density maps of polyamide desalination membranes made on an \
industrial line. Uneven density inside the film slowed water down, and thicker films could even be the more \
permeable ones.",
                why: "It gives manufacturers a clear target: an even film, not only a thin one, lets more water through without \
losing salt rejection.",
                recent: true, cite: "T. E. Culp et al., “Nanoscale control of internal inhomogeneity enhances water transport in desalination membranes”, Science (2021)", doi: "10.1126/science.abb8518", more: &[], ..N },
            Node { id: "polyester-ro", title: "Chlorine-proof polyester RO", year: "2024", y: 2024,
                people: "Yujian Yao, Xuan Zhang, Menachem Elimelech et al.",
                summary: "A polyester RO membrane, made by the same kind of interfacial reaction as polyamide, combined good water \
flow with high rejection of salt and boron. It fully resisted chlorine, and its very smooth surface \
collected less fouling and scale.",
                why: "Chlorine is the usual way to keep water systems clean, but it destroys polyamide, so plants must remove it \
before the membranes. A membrane that tolerates it could remove several pretreatment steps.",
                recent: true, cite: "Y. Yao et al., “More resilient polyester membranes for high-performance reverse osmosis desalination”, Science (2024)", doi: "10.1126/science.adk0632", more: &[], ..N },
            Node { id: "toray-2026", title: "Single-pass seawater RO elements", year: "2026", y: 2026,
                people: "Toray Industries",
                summary: "Toray announced seawater RO elements for sale from October 2026, with salt permeability \
up to 55% lower than its current models and better boron rejection. According to the company, new plants could drop \
the usual second RO pass.",
                why: "Removing the second pass cuts pumps, membranes and energy from a desalination plant. These are \
manufacturer figures, and field data will show how much is realised.",
                recent: true, cite: "Toray Industries, press release on next-generation seawater RO membranes (2026); no paper yet", doi: "", more: &[("Toray press release", "https://www.toray.com/news/article.html?contentId=jvkcoijc")], ..N },
            Node { id: "flocean", title: "Subsea desalination plant", year: "2026", y: 2026,
                people: "Flocean (Norway)",
                summary: "In June 2026 Flocean announced the first fresh water from Flocean One, an RO system about 500 m deep off \
Norway's west coast. At that depth the sea itself supplies much of the pressure that land plants make with \
pumps.",
                why: "The company says this cuts energy use by 40–50% compared with a coastal plant. That figure has not been \
confirmed independently, and the plant will show how well RO modules last on the seabed.",
                recent: true, cite: "Flocean, press release “Flocean produces first drinkable water from commercial scale subsea desalination plant” (22 June 2026)", doi: "", more: &[("Flocean press release (Business Wire)", "https://www.businesswire.com/news/home/20260622233879/en/")], ..N },
        ],
    },
    // 4 ─────────────────────────────────────────────────────────────────
    Field {
        id: "electro",
        title: "Electro-membrane processes",
        tagline: "Ion-exchange membranes moved by electric current",
        overview: "Give a membrane fixed electrical charges and it becomes selective for ions: negatively charged \
membranes pass cations, positively charged ones pass anions. Stack them alternately, apply a voltage, and you can \
desalinate water (electrodialysis), make chlorine and caustic soda, split water into acid and base, or run the process \
in reverse to harvest energy.",
        driving_force: "Electrical potential difference (current through the stack).",
        applications: "Brackish desalination, chlor-alkali, food and chemical processing, acid/base production, ocean carbon removal.",
        numbers: &[
            num("Energy to desalinate brackish water by electrodialysis", "About 0.3–1.5 kWh per m³", "Open-access study (2025)", "https://www.ncbi.nlm.nih.gov/pmc/articles/PMC12388712/"),
            num("Reported working life of electrodialysis membranes", "7–10 years", "Open-access study (2025)", "https://www.ncbi.nlm.nih.gov/pmc/articles/PMC12388712/"),
            num("Electricity to make caustic soda in the chlor-alkali process", "About 2,500 kWh per tonne", "Wikipedia: Chloralkali process", "https://en.wikipedia.org/wiki/Chloralkali_process"),
            num("Typical materials", "Polymers carrying fixed charges: sulfonic acid groups for cation exchange, quaternary amines for anion exchange", "US Patent 8,703,831", "https://patents.google.com/patent/US8703831B2/en"),
        ],
        hue: 145,
        nodes: &[
            Node { id: "meyer-strauss", title: "Multicompartment electrodialysis", year: "1940", y: 1940,
                people: "Kurt H. Meyer; W. Strauss",
                summary: "Meyer and Strauss proposed stacking many alternating anion- and cation-selective membranes \
between a single pair of electrodes, so that each electrode reaction serves many desalting cells. Modern ED and RED \
stacks still use this layout.",
                cite: "K. H. Meyer, W. Strauss, “La perméabilité des membranes VI. Sur le passage du courant électrique à travers des membranes sélectives”, Helvetica Chimica Acta (1940)", doi: "10.1002/hlca.19400230199", more: &[], ..N },
            Node { id: "iem", title: "Practical ion-exchange membranes", year: "1950", y: 1950,
                people: "Walter Juda; W. A. McRae (Ionics)",
                summary: "Juda and McRae made ion-exchange membranes that combined high selectivity, low electrical \
resistance and good strength. Within a few years Ionics was selling electrodialysis plants for brackish water.",
                why: "Without stable, low-resistance ion-exchange membranes there is no electrodialysis, no \
membrane chlor-alkali, no reverse electrodialysis and no fuel-cell membrane. Every electro-membrane technology \
on this map goes back to them.",
                landmark: true, red: true, cite: "W. Juda, W. A. McRae, “Coherent ion-exchange gels and membranes”, Journal of the American Chemical Society (1950)", doi: "10.1021/ja01158a528", more: &[], ..N },
            Node { id: "nafion", title: "Nafion", year: "late 1960s", y: 1967,
                people: "Walther Grot (DuPont)",
                summary: "Nafion is a perfluorinated sulfonic-acid polymer, a cation-exchange membrane with a Teflon \
backbone that survives chlorine and hot acid. It became the standard membrane for chlor-alkali cells and for \
proton-exchange-membrane fuel cells and electrolysers.",
                cite: "K. A. Mauritz, R. B. Moore, “State of understanding of Nafion”, Chemical Reviews (2004), review", doi: "10.1021/cr0207123", more: &[], ..N },
            Node { id: "edr", title: "Electrodialysis reversal (EDR)", year: "1970s", y: 1974,
                people: "Ionics",
                summary: "EDR switches the electrode polarity several times an hour, so scale and fouling that build \
up on one side are washed off. It made electrodialysis reliable for hard, dirty brackish waters.",
                cite: "W. E. Katz, “The electrodialysis reversal (EDR) process”, Desalination (1979)", doi: "10.1016/s0011-9164(00)88124-2", more: &[], ..N },
            Node { id: "chloralkali", title: "Membrane chlor-alkali cells", year: "1975", y: 1975,
                people: "Asahi Kasei and others",
                summary: "Perfluorinated membranes replaced mercury and asbestos-diaphragm cells in making chlorine \
and sodium hydroxide. The industry became cleaner and used less energy, and membrane cells are now the norm.",
                cite: "M. Seko et al., “Electrolysis cell design for ion exchange membrane chlor-alkali process”, in Electrochemical Cell Design (1984)", doi: "10.1007/978-1-4613-2795-0_7", more: &[], ..N },
            Node { id: "bipolar", title: "Bipolar membranes", year: "1970s–1980s", y: 1980,
                people: "Many groups; e.g. K. J. Liu, F. P. Chlanda",
                summary: "A bipolar membrane bonds a cation and an anion layer together. Under current, water splits \
at the junction into H⁺ and OH⁻, so salt can be turned into acid and base without adding chemicals.",
                cite: "J. Pärnamäe et al., “Bipolar membranes: a review on principles, latest developments, and applications”, Journal of Membrane Science (2021), review", doi: "10.1016/j.memsci.2020.118538", more: &[], ..N },
            Node { id: "mcdi", title: "Membrane capacitive deionization", year: "2010", y: 2010,
                people: "Maarten Biesheuvel; Bert van der Wal",
                summary: "Two porous electrodes pull salt ions out of water when a voltage is applied. Placing ion-exchange membranes \
in front of them stops ions of the wrong charge from leaking out, so more salt is removed. The paper backed \
its theory with pilot-plant data.",
                cite: "P. M. Biesheuvel, A. van der Wal, “Membrane capacitive deionization”, Journal of Membrane Science (2010)", doi: "10.1016/j.memsci.2009.09.043", more: &[], ..N },
            Node { id: "ocean-co2", title: "Electrodialysis for ocean CO₂ removal", year: "2025", y: 2025,
                people: "Captura; Ebb Carbon",
                summary: "Start-ups use electrodialysis to split seawater into acid and base streams. These are used \
to pull dissolved CO₂ out of the sea or to make the water more alkaline so that it absorbs more CO₂ from the air. \
Captura's plant in Hawaii, which began operating in early 2025, is designed for up to 1,000 t of CO₂ a year.",
                why: "It is one of the first pilots that tries to use membranes to remove carbon at climate scale. \
Storing the captured CO₂ and verifying the removal are still open questions.",
                recent: true, cite: "M. D. Eisaman et al., “CO₂ extraction from seawater using bipolar membrane electrodialysis”, Energy & Environmental Science (2012), the underlying method", doi: "10.1039/c2ee03393c", more: &[("IEEE Spectrum: Startups begin geoengineering the sea", "https://spectrum.ieee.org/ocean-carbon-removal")], ..N },
        ],
    },
    // 5 ─────────────────────────────────────────────────────────────────
    Field {
        id: "blue-energy",
        title: "Salinity-gradient (blue) energy",
        tagline: "Electricity from mixing fresh and salt water",
        overview: "Wherever a river meets the sea, energy is released as fresh and salt water mix, about 0.8 kWh \
per cubic metre of river water. Membranes can capture it. Reverse electrodialysis (RED) turns the salinity difference \
directly into current across ion-exchange membranes, and pressure-retarded osmosis (PRO) turns it into pressure \
that drives a turbine. Brine from desalination plants makes the gradient even larger.",
        driving_force: "Salinity (chemical potential) difference between two solutions.",
        applications: "Renewable baseload power at estuaries; energy recovery from desalination brine and salt works.",
        numbers: &[
            num("Energy released when river water mixes with the sea", "0.81 kWh per m³ of river water, of which PRO could recover at most 0.75", "Yip & Elimelech (2012)", "https://doi.org/10.1021/es300060m"),
            num("Calculated energy efficiency of reverse electrodialysis, with equal volumes of sea and river water", "About 33–44%", "Yip et al. (2014)", "https://doi.org/10.1021/es5005413"),
            num("Power that could really be extracted at the world's river mouths", "Estimates differ widely: 625 TWh a year (2016), later revised to 399 GW, or about 3,500 TWh a year", "Alvarez-Silva et al., Tethys Engineering", "https://tethys-engineering.pnnl.gov/publications/extended-assessment-globally-extractable-salinity-gradient-energy-river-mouths"),
            num("Typical materials for reverse electrodialysis", "Alternating cation- and anion-exchange membranes", "Weinstein & Leitz (1976)", "https://doi.org/10.1126/science.191.4227.557"),
        ],
        hue: 190,
        nodes: &[
            Node { id: "pattle", title: "Reverse electrodialysis proposed", year: "1954", y: 1954,
                people: "R. E. Pattle",
                summary: "Pattle built a 'hydroelectric pile' of alternating anion- and cation-exchange membranes fed \
with fresh and salt water. It produced electricity directly from mixing them: the first demonstration of RED.",
                why: "It showed that the energy of mixing can be turned straight into electricity with no turbine. \
This is the starting point for every RED stack since, including the lab RED rig of my own project.",
                landmark: true, red: true, cite: "R. E. Pattle, “Production of electric power by mixing fresh and salt water in the hydroelectric pile”, Nature (1954)", doi: "10.1038/174660a0", more: &[], ..N },
            Node { id: "loeb-pro", title: "Pressure-retarded osmosis", year: "1973–1975", y: 1975,
                people: "Sidney Loeb",
                summary: "Loeb, co-inventor of the RO membrane, proposed running osmosis against pressure: fresh water \
permeates into pressurised seawater, and the extra volume flow drives a turbine.",
                cite: "S. Loeb, “Osmotic power plants”, Science (1975)", doi: "10.1126/science.189.4203.654", more: &[], ..N },
            Node { id: "dialytic-battery", title: "The dialytic battery", year: "1976", y: 1976,
                people: "John Weinstein; Frank Leitz",
                summary: "Weinstein and Leitz modelled and tested a stack of alternating ion-exchange membranes that makes electricity \
from river and sea water, which is reverse electrodialysis. They judged that major, but not impossible, \
improvements were needed to make it affordable.",
                cite: "J. N. Weinstein, F. B. Leitz, “Electric power from differences in salinity: the dialytic battery”, Science (1976)", doi: "10.1126/science.191.4227.557", more: &[], ..N },
            Node { id: "statkraft", title: "Tofte osmotic prototype", year: "2009", y: 2009,
                people: "Statkraft (Norway)",
                summary: "The world's first osmotic power prototype, a PRO plant at Tofte, opened in November 2009. \
Membrane power density stayed too low to be economic, and Statkraft stopped the programme in 2013–2014.",
                cite: "S. E. Skilhagen, J. E. Dugstad, R. J. Aaberg, “Osmotic power: power production based on the osmotic pressure difference between waters with varying salt gradients”, Desalination (2008)", doi: "10.1016/j.desal.2007.02.045", more: &[("Wikipedia: Osmotic power", "https://en.wikipedia.org/wiki/Osmotic_power")], ..N },
            Node { id: "capmix", title: "Capacitive mixing", year: "2009", y: 2009,
                people: "Doriano Brogioli",
                summary: "Brogioli charged two porous electrodes in salt water, then replaced it with fresh water. The stored \
electrical energy rose, and the extra could be taken out. It is a way to harvest salinity differences \
without a turbine or a membrane stack.",
                cite: "D. Brogioli, “Extracting renewable energy from a salinity difference using a capacitor”, Physical Review Letters (2009)", doi: "10.1103/PhysRevLett.103.058501", more: &[], ..N },
            Node { id: "bnnt", title: "Nanotube osmotic power", year: "2013", y: 2013,
                people: "Alessandro Siria, Lydéric Bocquet et al.",
                summary: "A single boron-nitride nanotube between salt solutions carried a huge osmotic current, which \
projected to kilowatts per square metre of membrane, far beyond polymer membranes. This started the field of \
nanofluidic blue energy.",
                cite: "A. Siria et al., “Giant osmotic energy conversion measured in a single transmembrane boron nitride nanotube”, Nature (2013)", doi: "10.1038/nature11876", more: &[], ..N },
            Node { id: "redstack", title: "Afsluitdijk RED pilot", year: "2014", y: 2014,
                people: "REDstack (Netherlands)",
                summary: "A reverse-electrodialysis pilot opened in 2014 on the Afsluitdijk dam, where IJsselmeer fresh \
water meets the Wadden Sea. It tests RED stacks with real, unfiltered natural waters.",
                red: true, cite: "J. W. Post et al., “Salinity-gradient power: evaluation of pressure-retarded osmosis and reverse electrodialysis”, Journal of Membrane Science (2007), background from the Wetsus/REDstack group", doi: "10.1016/j.memsci.2006.11.018", more: &[("Wikipedia: Reverse electrodialysis", "https://en.wikipedia.org/wiki/Reverse_electrodialysis")], ..N },
            Node { id: "mos2", title: "Single-layer MoS₂ nanopores", year: "2016", y: 2016,
                people: "Jiandong Feng, Aleksandra Radenovic et al.",
                summary: "A nanopore in a single atomic layer of molybdenum disulfide behaved as an ultrathin, \
cation-selective membrane. The estimated power density was around 10⁶ W/m² for a single pore, which showed what \
atomically thin membranes might reach.",
                cite: "J. Feng et al., “Single-layer MoS₂ nanopores as nanopower generators”, Nature (2016)", doi: "10.1038/nature18593", more: &[], ..N },
            Node { id: "saltpower", title: "SaltPower, Denmark", year: "2023", y: 2023,
                people: "SaltPower; Nobian",
                summary: "A 100 kW osmotic plant began running in 2023 at a Danish salt works, using very concentrated \
brine against fresher water. It follows a 2021 prototype and is billed as the first commercial osmotic power plant.",
                why: "High-salinity industrial brine gives far more power per membrane area than seawater does, \
and the plant is a sign that osmotic power can pay its way in niche sites first.",
                recent: true, cite: "Nobian, “Pilot project with SaltPower” (company page); EU CORDIS project 954045", doi: "", more: &[("Nobian: Pilot project with SaltPower", "https://nobian.com/pilot-project-with-saltpower"), ("CORDIS project 954045", "https://cordis.europa.eu/project/id/954045")], ..N },
            Node { id: "sweetch", title: "Rhône osmotic test site", year: "2024", y: 2024,
                people: "Sweetch Energy; Compagnie Nationale du Rhône",
                summary: "Since October 2024 the French company Sweetch Energy has been testing its osmotic membranes at the Barcarin \
lock, where the Rhône meets the Mediterranean, with support from the river's operator CNR.",
                why: "The plants in Denmark and Fukuoka run on concentrated brine. This site tests the harder case, ordinary river and sea \
water, at the mouth of a major river. Published power figures conflict, so none is given here.",
                recent: true, cite: "L’Usine Nouvelle, 4 April 2025, pp. 82–83 (trade press); no peer-reviewed results yet", doi: "", more: &[("L’Usine Nouvelle article (PDF, in French)", "https://www.syndicat-energies-renouvelables.fr/wp-content/uploads/2025/05/Usine-Nouvelle-04-04-2025-Pages-8283.pdf")], ..N },
            Node { id: "fukuoka", title: "Fukuoka osmotic power plant", year: "2025", y: 2025,
                people: "Fukuoka District Waterworks Agency",
                summary: "Japan's first osmotic power plant began operating on 5 August 2025 at the Uminonakamichi Nata \
desalination centre. Fresher water flows through its membranes into the concentrated brine left over from \
desalination, and the pressure this builds drives a turbine. It is expected to generate roughly 880,000 kWh a year. It is reported as the world's second full-scale osmotic plant, after \
Denmark's.",
                why: "Pairing osmotic power with an existing desalination plant turns the brine into a source of \
energy. After Norway's 2014 setback, Fukuoka is the largest sign so far that salinity-gradient power can run \
continuously at a real site.",
                landmark: true, recent: true, cite: "Fukuoka District Waterworks Agency; press reports, August 2025. No peer-reviewed paper yet", doi: "", more: &[("Wikipedia: Fukuoka Osmotic Power Plant", "https://en.wikipedia.org/wiki/Fukuoka_Osmotic_Power_Plant"), ("New Atlas: Japan opens osmotic power plant", "https://newatlas.com/energy/electricity-through-osmosis-japan-opens-worlds-second-osmotic/")], ..N },
        ],
    },
    // 6 ─────────────────────────────────────────────────────────────────
    Field {
        id: "gas",
        title: "Gas separation",
        tagline: "Sorting molecules of gas by size and solubility",
        overview: "Dense polymer membranes let some gases through faster than others: hydrogen and CO₂ are fast, \
nitrogen and methane are slow. That allows hydrogen recovery, nitrogen generation, natural-gas cleaning and carbon \
capture without boiling or freezing anything. The field's central problem is the trade-off between permeability \
and selectivity, which the Robeson upper bound maps out.",
        driving_force: "Partial-pressure difference of each gas.",
        applications: "H₂ recovery, N₂ from air, CO₂ removal from natural gas and biogas, carbon capture.",
        numbers: &[
            num("Largest membrane CO₂-capture plant (design value)", "150 tonnes of CO₂ a day", "MTR Carbon Capture", "https://mtrccs.com/projects/dry-fork-150-ton-demonstration-plant/"),
            num("CO₂/CH₄ selectivity of the pure polymers (35 °C, 2 atm)", "Polysulfone 22 · cellulose acetate 33 · polyimides 58–102", "Review in Membranes (2022)", "https://doi.org/10.3390/membranes12010071"),
            num("Typical materials", "Cellulose acetate, polysulfone and polyimide", "Review in Membranes (2022)", "https://doi.org/10.3390/membranes12010071"),
        ],
        hue: 0,
        nodes: &[
            Node { id: "graham-gas", title: "Gas permeation through rubber", year: "1866", y: 1866,
                people: "Thomas Graham",
                summary: "Graham found that gases cross a rubber film by dissolving into it and diffusing, not by \
flowing through holes, and he enriched oxygen from air this way. It was the first statement of the \
solution–diffusion idea.",
                cite: "T. Graham, “On the absorption and dialytic separation of gases by colloid septa”, Philosophical Transactions of the Royal Society (1866)", doi: "10.1098/rstl.1866.0018", more: &[], ..N },
            Node { id: "k25", title: "Gaseous diffusion of uranium", year: "1945", y: 1945,
                people: "Manhattan Project (K-25, Oak Ridge)",
                summary: "Thousands of porous nickel-based barriers enriched uranium hexafluoride by Knudsen \
diffusion. It was the first membrane separation on an enormous industrial scale.",
                cite: "P. Massignon, “Gaseous diffusion”, in Uranium Enrichment, Topics in Applied Physics (1979)", doi: "10.1007/3-540-09385-0_17", more: &[("Wikipedia: Gaseous diffusion", "https://en.wikipedia.org/wiki/Gaseous_diffusion")], ..N },
            Node { id: "prism", title: "Prism hydrogen membranes", year: "1979–1980", y: 1980,
                people: "Jay Henis; Mary Tripodi (Monsanto)",
                summary: "Monsanto coated asymmetric polysulfone hollow fibres with a thin silicone layer that plugged \
defects. These were the first gas-separation membranes to succeed commercially, recovering hydrogen in ammonia plants.",
                why: "Prism launched the gas-separation industry. Nitrogen generators, natural-gas sweetening and \
today's carbon-capture membranes all followed, and the defect-sealing coating method is still used.",
                landmark: true, cite: "J. M. S. Henis, M. K. Tripodi, “Composite hollow fiber membranes for gas separation: the resistance model approach”, Journal of Membrane Science (1981)", doi: "10.1016/S0376-7388(00)82312-1", more: &[], ..N },
            Node { id: "carbon-sieve", title: "Carbon molecular sieve membranes", year: "1983", y: 1983,
                people: "Jacob Koresh; Abraham Soffer",
                summary: "Heating a polymer until only carbon is left gave a membrane whose pores are no wider than single molecules. \
It was both more permeable and more selective than the polymer membranes known then, and heat treatment \
could tune the pores.",
                cite: "J. E. Koresh, A. Soffer, “Molecular sieve carbon permselective membrane. Part I. Presentation of a new device for gas mixture separation”, Separation Science and Technology (1983)", doi: "10.1080/01496398308068576", more: &[], ..N },
            Node { id: "robeson", title: "Robeson upper bound", year: "1991 / 2008", y: 1991,
                people: "Lloyd M. Robeson",
                summary: "Plotting selectivity against permeability for hundreds of polymers, Robeson found an upper \
limit that no polymer crossed. Beating 'the Robeson line' became the benchmark for any new gas-separation material.",
                cite: "L. M. Robeson, “Correlation of separation factor versus permeability for polymeric membranes”, Journal of Membrane Science (1991)", doi: "10.1016/0376-7388(91)80060-j", more: &[("L. M. Robeson, “The upper bound revisited”, J. Membr. Sci. (2008)", "https://doi.org/10.1016/j.memsci.2008.04.030")], ..N },
            Node { id: "pims", title: "Polymers of intrinsic microporosity", year: "2004", y: 2004,
                people: "Peter Budd; Neil McKeown",
                summary: "PIMs have rigid, contorted backbones that cannot pack tightly, so they trap free volume as \
micropores. They have very high gas permeability and helped push the upper bound outward.",
                cite: "P. M. Budd et al., “Polymers of intrinsic microporosity (PIMs): robust, solution-processable, organic nanoporous materials”, Chemical Communications (2004)", doi: "10.1039/b311764b", more: &[], ..N },
            Node { id: "tr", title: "Thermally rearranged polymers", year: "2007", y: 2007,
                people: "Ho Bum Park; Young Moo Lee et al.",
                summary: "Heating certain polyimides rearranges them into rigid polybenzoxazoles with hourglass-shaped \
cavities. The resulting membranes separate CO₂ from methane far beyond the 1991 upper bound.",
                cite: "H. B. Park et al., “Polymers with cavities tuned for fast selective transport of small molecules and ions”, Science (2007)", doi: "10.1126/science.1146744", more: &[], ..N },
            Node { id: "ml-polymers", title: "Machine-learned gas membranes", year: "2020", y: 2020,
                people: "J. Wesley Barnett, Sanat Kumar et al. (Columbia)",
                summary: "A model trained on measured gas data for about 700 polymers predicted the behaviour of over 11,000 untested \
ones. The team made two of the most promising, and both beat the known upper bound for separating CO₂ from \
methane.",
                why: "Membrane polymers used to be found by trial and error. Here predictions were tested in the laboratory and \
held up, which is the step many computer-only studies leave out.",
                recent: true, cite: "J. W. Barnett et al., “Designing exceptional gas-separation polymer membranes using machine learning”, Science Advances (2020)", doi: "10.1126/sciadv.aaz4301", more: &[], ..N },
            Node { id: "mtr", title: "Large CO₂-capture membrane plant", year: "2024", y: 2024,
                people: "MTR Carbon Capture (USA)",
                summary: "In October 2024 MTR announced the completion of a membrane plant at a coal power station near Gillette, \
Wyoming. It is designed to capture 150 tonnes of CO₂ a day, about 90% of the CO₂ in the gas it treats.",
                why: "The company calls it the world's largest membrane-based carbon-capture plant. These are design figures: no \
operating results had been found when this entry was written.",
                recent: true, cite: "MTR Carbon Capture, press release on completion of the Dry Fork plant (October 2024)", doi: "", more: &[("MTR: Dry Fork 150-ton demonstration plant", "https://mtrccs.com/projects/dry-fork-150-ton-demonstration-plant/"), ("US DOE / NETL announcement", "https://netl.doe.gov/node/14427")], ..N },
            Node { id: "graphene-co2", title: "Scalable graphene membranes for CO₂", year: "2025", y: 2025,
                people: "Kumar Varoon Agrawal group (EPFL)",
                summary: "EPFL researchers made porous single-layer graphene membranes for carbon capture in larger \
areas, and a direct-transfer method inside the module brought failures close to zero. A companion study estimated \
that improved graphene could cut capture costs from flue gas by 30–40%.",
                why: "Atom-thin membranes have the highest possible permeance, and making them reliably at scale is \
the step that decides whether they ever leave the laboratory.",
                recent: true, cite: "Hao et al., “Scalable synthesis of CO₂-selective porous single-layer graphene membranes”, Nature Chemical Engineering (2025)", doi: "10.1038/s44286-025-00203-z", more: &[("ScienceDaily (EPFL news), April 2025", "https://www.sciencedaily.com/releases/2025/04/250411105855.htm")], ..N },
        ],
    },
    // 7 ─────────────────────────────────────────────────────────────────
    Field {
        id: "osmotic-thermal",
        title: "Osmotic, thermal & solvent processes",
        tagline: "Forward osmosis, membrane distillation, pervaporation",
        overview: "Not every membrane needs a high-pressure pump. Forward osmosis lets a concentrated draw solution \
pull water across. Membrane distillation uses a water-repellent membrane and a temperature difference so that only \
vapour passes. Pervaporation separates liquid mixtures by evaporating one component through a dense film. Organic \
solvent membranes now aim at the most energy-hungry separations in industry, such as crude-oil fractionation.",
        driving_force: "Osmotic pressure difference, vapour-pressure (temperature) difference, or chemical affinity.",
        applications: "Brine concentration, low-grade-heat desalination, ethanol dehydration, solvent recovery, refining.",
        numbers: &[
            num("Hot side in membrane distillation", "Up to about 80 °C, so waste heat can drive it", "Wikipedia: Membrane distillation", "https://en.wikipedia.org/wiki/Membrane_distillation"),
            num("Pore size in membrane distillation", "0.1–0.5 µm", "Wikipedia: Membrane distillation", "https://en.wikipedia.org/wiki/Membrane_distillation"),
            num("Typical materials for membrane distillation", "Water-repellent PTFE, PVDF or polypropylene", "Wikipedia: Membrane distillation", "https://en.wikipedia.org/wiki/Membrane_distillation"),
            num("Typical materials for pervaporation", "Polyvinyl alcohol, and zeolite A among the inorganic ones", "Wikipedia: Pervaporation", "https://en.wikipedia.org/wiki/Pervaporation"),
        ],
        hue: 330,
        nodes: &[
            Node { id: "kober", title: "Pervaporation named", year: "1917", y: 1917,
                people: "P. A. Kober",
                summary: "Kober noticed that water evaporated from a sealed collodion bag as if the bag were not there, \
and he named the effect 'pervaporation': permeation followed by evaporation.",
                cite: "P. A. Kober, “Pervaporation, perstillation and percrystallization”, Journal of the American Chemical Society (1917)", doi: "10.1021/ja02250a011", more: &[], ..N },
            Node { id: "md", title: "Membrane distillation", year: "1960s", y: 1967,
                people: "Bruce Bodell (patents); M. E. Findley (first study, 1967)",
                summary: "Membrane distillation passes vapour through a porous hydrophobic membrane from warm salty \
water to a cold side, leaving salts behind. Bodell patented the idea in the 1960s, and Findley published the first \
experimental study in 1967. It can use low-grade waste heat and treat brines too salty for RO.",
                cite: "M. E. Findley, “Vaporization through porous membranes”, Industrial & Engineering Chemistry Process Design and Development (1967)", doi: "10.1021/i260022a013", more: &[("B. R. Bodell, US Patent 3,361,645 (1968)", "https://patents.google.com/patent/US3361645A")], ..N },
            Node { id: "gft", title: "First pervaporation plant", year: "1982", y: 1982,
                people: "GFT (Germany)",
                summary: "GFT's poly(vinyl alcohol) composite membranes dehydrated ethanol beyond the azeotrope that \
distillation cannot cross. It was the first large industrial pervaporation plant.",
                cite: "U. Sander, P. Soukup, “Design and operation of a pervaporation plant for ethanol dehydration”, Journal of Membrane Science (1988)", doi: "10.1016/0376-7388(88)80036-x", more: &[], ..N },
            Node { id: "max-dewax", title: "Max-Dewax solvent recovery", year: "1998", y: 1998,
                people: "Mobil; W. R. Grace",
                summary: "In May 1998 Mobil's Beaumont refinery in Texas began using polyimide membranes to recover cold solvent from \
lubricating oil. It was the first commercial installation of the process and an early large-scale use of \
nanofiltration in organic solvents.",
                cite: "L. S. White, A. R. Nitsch, “Solvent recovery from lube oil filtrates with a polyimide membrane”, Journal of Membrane Science (2000)", doi: "10.1016/s0376-7388(00)00517-2", more: &[("Oil & Gas Journal: New membrane process", "https://www.ogj.com/home/article/17230013/new-membrane-process-debottlenecks-solvent-dewaxing-unit")], ..N },
            Node { id: "naa-plant", title: "Zeolite pervaporation plant", year: "2001", y: 2001,
                people: "Yoshio Morigami; Hidetoshi Kita et al.",
                summary: "This paper described the first large-scale pervaporation plant with zeolite membranes: 16 modules of 125 \
tubes each. It takes solvents such as ethanol from 90% purity to less than 0.2% water.",
                cite: "Y. Morigami, M. Kondo, J. Abe, H. Kita, K. Okamoto, “The first large-scale pervaporation plant using tubular-type module with zeolite NaA membrane”, Separation and Purification Technology (2001)", doi: "10.1016/s1383-5866(01)00109-5", more: &[], ..N },
            Node { id: "fo", title: "Ammonia–CO₂ forward osmosis", year: "2005", y: 2005,
                people: "Jeffrey McCutcheon; Robert McGinnis; Menachem Elimelech",
                summary: "A highly concentrated draw solution of ammonium salts pulls water from seawater by forward \
osmosis. Gentle heating then decomposes the draw into ammonia and CO₂ gases, which leaves fresh water and can be recycled.",
                cite: "J. R. McCutcheon, R. L. McGinnis, M. Elimelech, “A novel ammonia–carbon dioxide forward (direct) osmosis desalination process”, Desalination (2005)", doi: "10.1016/j.desal.2004.11.002", more: &[], ..N },
            Node { id: "osro", title: "Reverse osmosis for solvents", year: "2016", y: 2016,
                people: "Dong-Yeun Koh; Ryan Lively et al.",
                summary: "Carbon molecular sieve membranes separated organic liquids by reverse osmosis at room temperature. They \
could even tell apart xylene isomers, molecules with the same formula and almost the same size.",
                cite: "D.-Y. Koh, B. A. McCool, H. W. Deckman, R. P. Lively, “Reverse osmosis molecular differentiation of organic liquids using carbon molecular sieve membranes”, Science (2016)", doi: "10.1126/science.aaf1343", more: &[], ..N },
            Node { id: "spiro-crude", title: "Spirocyclic polymers for crude oil", year: "2020", y: 2020,
                people: "Kirstie Thompson, Ryan Lively, M. G. Finn et al.",
                summary: "A new family of rigid, porous polymers separated small organic molecules while soaked in solvent. The \
membranes split light shale crude oil by molecular size without boiling it.",
                why: "Refineries separate crude by distillation, which uses a great deal of heat. This showed that a membrane can \
do part of that work on real crude, and the 2026 crude-oil result in this field came six years later.",
                recent: true, cite: "K. A. Thompson et al., “N-Aryl–linked spirocyclic polymers for membrane separations of complex hydrocarbon mixtures”, Science (2020)", doi: "10.1126/science.aba9806", more: &[], ..N },
            Node { id: "crude-oil", title: "Room-temperature crude-oil separation", year: "2026", y: 2026,
                people: "KAIST & Georgia Tech teams",
                summary: "Reported in June 2026, an inexpensive polyacrylonitrile membrane separated crude-oil fractions \
at room temperature. Heavy hydrocarbons settle in its pores and narrow them into sub-2 nm channels, so what would \
normally be fouling becomes the separating layer.",
                why: "Distilling crude oil is one of the largest energy uses in industry. Even partly replacing heat \
with membranes could save a large share of a refinery's energy, though this is still at the research stage.",
                recent: true, cite: "Choi et al., “Crude oil fractionation by means of mesoporous polyacrylonitrile membranes”, Nature (2026)", doi: "10.1038/s41586-026-10677-3", more: &[("Georgia Tech news, June 2026", "https://news.research.gatech.edu/2026/06/24/researchers-discover-membrane-based-approach-more-sustainable-oil-refining-0")], ..N },
        ],
    },
    // 8 ─────────────────────────────────────────────────────────────────
    Field {
        id: "biological",
        title: "Biological membranes",
        tagline: "The membranes that make life possible",
        overview: "Every living cell is wrapped in a membrane about 5 nm thick: a lipid bilayer studded with proteins \
that pump, channel and sense. Working out its structure, and how ions and water cross it, took a century and earned \
several Nobel Prizes. Biology also gives membrane engineers their best benchmarks: a single aquaporin passes billions of \
water molecules a second and reject almost every ion.",
        driving_force: "Electrochemical gradients maintained by ion pumps (ATP).",
        applications: "Physiology and medicine, drug design, biomimetic membranes.",
        numbers: &[
            num("Thickness of the lipid bilayer", "About 4 nm", "Cell Biology by the Numbers", "https://book.bionumbers.org/what-is-the-thickness-of-the-cell-membrane/"),
            num("Voltage across the inner membrane of mitochondria", "About 160 mV", "Cell Biology by the Numbers", "https://book.bionumbers.org/what-is-the-electric-potential-difference-across-membranes/"),
            num("Ions passing through one open channel", "About 10 million a second", "Cell Biology by the Numbers", "https://book.bionumbers.org/how-many-ions-pass-through-an-ion-channel-per-second/"),
            num("Water molecules passing through one aquaporin", "Thousands of millions a second", "NobelPrize.org", "https://www.nobelprize.org/prizes/chemistry/2003/popular-information/"),
        ],
        hue: 285,
        nodes: &[
            Node { id: "overton", title: "Lipid nature of the cell membrane", year: "1895–1899", y: 1899,
                people: "Charles Ernest Overton",
                summary: "Overton found that substances which dissolve in oil enter cells faster, and concluded that the \
cell is coated in a lipid-like layer.",
                cite: "E. Overton, “Ueber die osmotischen Eigenschaften der Zelle in ihrer Bedeutung für die Toxikologie und Pharmakologie”, Zeitschrift für Physikalische Chemie (1897)", doi: "10.1515/zpch-1897-2220", more: &[("Wikipedia: Charles Ernest Overton", "https://en.wikipedia.org/wiki/Charles_Ernest_Overton")], ..N },
            Node { id: "gorter", title: "The lipid bilayer", year: "1925", y: 1925,
                people: "Evert Gorter; François Grendel",
                summary: "Lipids extracted from red blood cells and spread on water covered about twice the cells' \
surface area, so the membrane had to be a double layer: the bilayer.",
                cite: "E. Gorter, F. Grendel, “On bimolecular layers of lipoids on the chromocytes of the blood”, Journal of Experimental Medicine (1925)", doi: "10.1084/jem.41.4.439", more: &[], ..N },
            Node { id: "goldman", title: "Goldman equation", year: "1943", y: 1943,
                people: "David E. Goldman",
                summary: "Goldman worked out the voltage across a membrane that several ions can cross, assuming a constant electric \
field inside it. Hodgkin and Katz applied it to nerve cells in 1949, and the Goldman–Hodgkin–Katz equation \
is still taught today.",
                cite: "D. E. Goldman, “Potential, impedance, and rectification in membranes”, Journal of General Physiology (1943)", doi: "10.1085/jgp.27.1.37", more: &[("A. L. Hodgkin, B. Katz, “The effect of sodium ions on the electrical activity of the giant axon of the squid”, Journal of Physiology (1949)", "https://doi.org/10.1113/jphysiol.1949.sp004310")], ..N },
            Node { id: "hh", title: "Hodgkin–Huxley model", year: "1952", y: 1952,
                people: "Alan Hodgkin; Andrew Huxley",
                summary: "Measuring currents in the squid giant axon, they showed that nerve impulses come from \
voltage-dependent changes in membrane permeability to Na⁺ and K⁺. Their equations still define how excitable \
membranes are modelled. Nobel Prize 1963.",
                cite: "A. L. Hodgkin, A. F. Huxley, “A quantitative description of membrane current and its application to conduction and excitation in nerve”, Journal of Physiology (1952)", doi: "10.1113/jphysiol.1952.sp004764", more: &[("NobelPrize.org: Physiology or Medicine 1963", "https://www.nobelprize.org/prizes/medicine/1963/summary/")], ..N },
            Node { id: "na-k-pump", title: "The sodium–potassium pump", year: "1957", y: 1957,
                people: "Jens Christian Skou",
                summary: "In crab nerves Skou found an enzyme that splits ATP and moves ions: it pumps sodium out of the cell and \
potassium in. It was the first ion-transporting enzyme known, and it won him a share of the 1997 Nobel Prize \
in Chemistry.",
                cite: "J. C. Skou, “The influence of some cations on an adenosine triphosphatase from peripheral nerves”, Biochimica et Biophysica Acta (1957)", doi: "10.1016/0006-3002(57)90343-8", more: &[("NobelPrize.org: Chemistry 1997", "https://www.nobelprize.org/prizes/chemistry/1997/press-release/")], ..N },
            Node { id: "chemiosmosis", title: "Chemiosmotic theory", year: "1961", y: 1961,
                people: "Peter Mitchell",
                summary: "Mitchell proposed that cells store energy as a difference in protons across a membrane. Respiration or light \
pumps protons to one side, and their flow back through an enzyme makes ATP. The idea met strong resistance \
before it won the 1978 Nobel Prize in Chemistry.",
                why: "It explains how mitochondria, chloroplasts and bacteria make their energy, and it works only because a \
membrane keeps the protons apart. It is the living version of getting power from an ion gradient.",
                landmark: true, cite: "P. Mitchell, “Coupling of phosphorylation to electron and hydrogen transfer by a chemi-osmotic type of mechanism”, Nature (1961)", doi: "10.1038/191144a0", more: &[("NobelPrize.org: Chemistry 1978", "https://www.nobelprize.org/prizes/chemistry/1978/summary/")], ..N },
            Node { id: "liposomes", title: "Liposomes", year: "1965", y: 1965,
                people: "Alec Bangham; M. M. Standish; J. C. Watkins",
                summary: "Phospholipids swollen in water close up into tiny layered spheres that trap salt and let it leak out only \
slowly, much like a cell membrane. Later named liposomes, they became a standard model membrane and a \
carrier for medicines.",
                cite: "A. D. Bangham, M. M. Standish, J. C. Watkins, “Diffusion of univalent ions across the lamellae of swollen phospholipids”, Journal of Molecular Biology (1965)", doi: "10.1016/s0022-2836(65)80093-6", more: &[("Wikipedia: Liposome", "https://en.wikipedia.org/wiki/Liposome")], ..N },
            Node { id: "fluid-mosaic", title: "Fluid mosaic model", year: "1972", y: 1972,
                people: "S. J. Singer; Garth Nicolson",
                summary: "In the fluid mosaic model the membrane is a two-dimensional fluid of lipids in which \
proteins float and move. Some proteins sit on the surface and others span the whole bilayer.",
                why: "It is the picture of the cell membrane in every biology textbook, and it explained how \
transporters, channels and receptors can work inside a lipid sheet.",
                landmark: true, cite: "S. J. Singer, G. L. Nicolson, “The fluid mosaic model of the structure of cell membranes”, Science (1972)", doi: "10.1126/science.175.4023.720", more: &[], ..N },
            Node { id: "patch-clamp", title: "Patch clamp", year: "1976", y: 1976,
                people: "Erwin Neher; Bert Sakmann",
                summary: "Sealing a glass micropipette onto a cell membrane let them record the current through a \
single ion channel opening and closing. Nobel Prize 1991.",
                cite: "E. Neher, B. Sakmann, “Single-channel currents recorded from membrane of denervated frog muscle fibres”, Nature (1976)", doi: "10.1038/260799a0", more: &[("NobelPrize.org: Physiology or Medicine 1991", "https://www.nobelprize.org/prizes/medicine/1991/summary/")], ..N },
            Node { id: "aquaporin", title: "Aquaporins: water channels", year: "1992", y: 1992,
                people: "Peter Agre",
                summary: "Frog eggs that expressed the red-cell protein CHIP28 swelled and burst in dilute water, which \
proved it was a dedicated water channel. Agre shared the 2003 Nobel Prize in Chemistry for the discovery.",
                why: "Aquaporins pass water extremely fast while blocking protons and salts, close to the ideal \
desalination membrane. They inspired biomimetic aquaporin membranes and artificial water channels.",
                landmark: true, cite: "G. M. Preston, T. P. Carroll, W. B. Guggino, P. Agre, “Appearance of water channels in Xenopus oocytes expressing red cell CHIP28 protein”, Science (1992)", doi: "10.1126/science.256.5055.385", more: &[("P. Agre, “Aquaporin water channels” (Nobel lecture), Angewandte Chemie (2004)", "https://doi.org/10.1002/anie.200460804")], ..N },
            Node { id: "atp-synthase", title: "Structure of ATP synthase", year: "1994", y: 1994,
                people: "Jan Pieter Abrahams; John Walker et al.",
                summary: "The crystal structure of the enzyme's working head showed its three active sites caught in three different \
states. That supported the idea that a central shaft rotates to make ATP. Walker shared the 1997 Nobel Prize \
in Chemistry.",
                cite: "J. P. Abrahams, A. G. W. Leslie, R. Lutter, J. E. Walker, “Structure at 2.8 Å resolution of F1-ATPase from bovine heart mitochondria”, Nature (1994)", doi: "10.1038/370621a0", more: &[("NobelPrize.org: Chemistry 1997", "https://www.nobelprize.org/prizes/chemistry/1997/press-release/")], ..N },
            Node { id: "lipid-rafts", title: "Lipid rafts", year: "1997", y: 1997,
                people: "Kai Simons; Elina Ikonen",
                summary: "Simons and Ikonen proposed that some lipids and cholesterol cluster into small moving platforms inside the \
fluid membrane. Proteins gather on these rafts to pass signals and to be carried around the cell.",
                cite: "K. Simons, E. Ikonen, “Functional rafts in cell membranes”, Nature (1997)", doi: "10.1038/42408", more: &[], ..N },
            Node { id: "kcsa", title: "Structure of a K⁺ channel", year: "1998", y: 1998,
                people: "Roderick MacKinnon",
                summary: "The crystal structure of the KcsA channel showed a selectivity filter that strips water from \
K⁺ ions and lets them through about 10,000 times faster than smaller Na⁺. MacKinnon shared the 2003 Nobel Prize.",
                cite: "D. A. Doyle et al., “The structure of the potassium channel: molecular basis of K⁺ conduction and selectivity”, Science (1998)", doi: "10.1126/science.280.5360.69", more: &[("NobelPrize.org: Chemistry 2003", "https://www.nobelprize.org/prizes/chemistry/2003/summary/")], ..N },
            Node { id: "piezo", title: "Piezo touch channels", year: "2010", y: 2010,
                people: "Bertrand Coste; Ardem Patapoutian et al.",
                summary: "By switching off genes one at a time, this team found two proteins, Piezo1 and Piezo2, that cells need to \
turn pressure into an electrical signal. Piezo2 proved essential for touch, and Patapoutian shared the 2021 \
Nobel Prize in Physiology or Medicine.",
                cite: "B. Coste et al., “Piezo1 and Piezo2 are essential components of distinct mechanically activated cation channels”, Science (2010)", doi: "10.1126/science.1193270", more: &[("NobelPrize.org: Medicine 2021", "https://www.nobelprize.org/prizes/medicine/2021/press-release/")], ..N },
            Node { id: "trpv1", title: "TRPV1 seen by cryo-EM", year: "2013", y: 2013,
                people: "Maofu Liao; Erhu Cao; David Julius; Yifan Cheng",
                summary: "Electron cryo-microscopy resolved the TRPV1 channel, which responds to heat and chilli, at 3.4 Å without \
growing a crystal. It opened the way to seeing many membrane proteins that refuse to crystallise.",
                cite: "M. Liao, E. Cao, D. Julius, Y. Cheng, “Structure of the TRPV1 ion channel determined by electron cryo-microscopy”, Nature (2013)", doi: "10.1038/nature12822", more: &[], ..N },
        ],
    },
    // 9 ─────────────────────────────────────────────────────────────────
    Field {
        id: "medical",
        title: "Medical membranes",
        tagline: "Artificial kidneys and lungs",
        overview: "Membranes replace failing organs. Hemodialysis keeps millions of people with kidney failure alive, \
and membrane oxygenators take over from the lungs during heart surgery and in ECMO. In both, blood flows on one \
side of a membrane and a cleaning fluid or oxygen flows on the other.",
        driving_force: "Concentration differences (diffusion) plus a small pressure difference (ultrafiltration).",
        applications: "Hemodialysis, hemofiltration, plasma separation, oxygenators and ECMO, drug delivery.",
        numbers: &[
            num("Usual hemodialysis schedule at a centre", "Three times a week, about 4 hours each", "NIDDK (US National Institutes of Health)", "https://www.niddk.nih.gov/health-information/kidney-disease/kidney-failure/hemodialysis"),
            num("Extra fluid pulled through the membrane in high-dose hemodiafiltration", "25.3 litres per session on average in the CONVINCE trial", "New England Journal of Medicine (2023)", "https://doi.org/10.1056/NEJMoa2304820"),
            num("Typical materials", "Polysulfone and polyethersulfone; also PMMA, polyacrylonitrile and cellulose-based membranes", "Advanced Fiber Materials (2023)", "https://pmc.ncbi.nlm.nih.gov/articles/PMC10068248"),
        ],
        hue: 350,
        nodes: &[
            Node { id: "vividiffusion", title: "Dialysis of living blood", year: "1914", y: 1914,
                people: "John J. Abel; Leonard Rowntree; Benjamin Turner",
                summary: "Abel's team led the blood of living animals through thin collodion tubes surrounded by fluid, then returned \
it to the body. They called it vividiffusion. It was a forerunner of the dialysis machine, about 30 years \
before Kolff treated patients.",
                cite: "J. J. Abel, L. G. Rowntree, B. B. Turner, “On the removal of diffusible substances from the circulating blood of living animals by dialysis”, Journal of Pharmacology and Experimental Therapeutics (1914)", doi: "10.1016/s0022-3565(25)08227-8", more: &[("History of Medicine: Abel, Rowntree and Turner", "https://historyofmedicine.com/id/1138")], ..N },
            Node { id: "kolff", title: "Artificial kidney", year: "1943", y: 1943,
                people: "Willem Kolff",
                summary: "In occupied Netherlands, Kolff wound cellophane sausage casing around a rotating drum in a \
bath of dialysate and passed patients' blood through it. In 1945 the machine saved a patient's life for the first time.",
                why: "It was the first artificial organ. It proved a synthetic membrane could do a vital organ's job, \
and it led to the dialysis that millions of people depend on today.",
                landmark: true, cite: "W. J. Kolff, H. T. J. Berk et al., “The artificial kidney: a dialyser with a great area”, Acta Medica Scandinavica (1944)", doi: "10.1111/j.0954-6820.1944.tb03951.x", more: &[("Wikipedia: Willem Johan Kolff", "https://en.wikipedia.org/wiki/Willem_Johan_Kolff")], ..N },
            Node { id: "scribner", title: "Long-term dialysis", year: "1960", y: 1960,
                people: "Belding Scribner",
                summary: "Scribner's permanent Teflon arteriovenous shunt meant a patient could be connected again and \
again. Dialysis changed from an emergency treatment into a lifelong therapy.",
                cite: "W. Quinton, D. Dillard, B. H. Scribner, “Cannulation of blood vessels for prolonged hemodialysis”, Trans. ASAIO (1960); reprinted in Hemodialysis International (2004)", doi: "10.1111/j.1492-7535.2004.00080.x", more: &[], ..N },
            Node { id: "hf-dialyser", title: "Hollow-fibre dialyser", year: "late 1960s", y: 1967,
                people: "Richard D. Stewart; Dow Chemical",
                summary: "Packing thousands of hollow fibres into a cartridge gave a compact, disposable artificial \
kidney with a large membrane area. Clinical trials in the early 1970s confirmed it, and modern dialysers use the \
same design.",
                cite: "F. A. Gotch et al., “Development and long term clinical evaluation of a thromboresistant hollow fiber kidney (HFK)”, ASAIO Journal (1972)", doi: "10.1097/00002480-197201000-00038", more: &[("Wikipedia: Hemodialysis", "https://en.wikipedia.org/wiki/Hemodialysis")], ..N },
            Node { id: "ecmo", title: "Membrane oxygenator & ECMO", year: "1971", y: 1971,
                people: "Theodor Kolobow; J. Donald Hill et al.",
                summary: "Silicone membrane lungs let oxygen and CO₂ exchange without bubbling gas through the blood. \
In 1971 a patient was supported on extracorporeal membrane oxygenation (ECMO) for several days and survived.",
                cite: "J. D. Hill et al., “Prolonged extracorporeal oxygenation for acute post-traumatic respiratory failure (shock-lung syndrome)”, New England Journal of Medicine (1972)", doi: "10.1056/nejm197203232861204", more: &[("T. Kolobow et al., the disposable spiral membrane lung (1970)", "https://doi.org/10.1007/978-1-4684-1857-6_17")], ..N },
            Node { id: "islets", title: "Encapsulated insulin cells", year: "1980", y: 1980,
                people: "Franklin Lim; Anthony Sun",
                summary: "Lim and Sun sealed insulin-making islets inside tiny membrane capsules and implanted them in diabetic rats. \
One implant corrected the diabetes for two to three weeks.",
                cite: "F. Lim, A. M. Sun, “Microencapsulated islets as bioartificial endocrine pancreas”, Science (1980)", doi: "10.1126/science.6776628", more: &[], ..N },
            Node { id: "convince", title: "Hemodiafiltration lowers deaths", year: "2023", y: 2023,
                people: "Peter Blankestijn et al. (CONVINCE trial)",
                summary: "In a trial of 1,360 people with kidney failure, half had standard high-flux dialysis and half had high-dose \
hemodiafiltration, which also pulls at least 23 litres of fluid through the membrane each session. After a \
median of 30 months, 17.3% had died in the hemodiafiltration group and 21.9% in the dialysis group.",
                why: "It is strong evidence that how a dialysis membrane is used can affect survival. Everyone in the trial was \
judged able to reach the high dose, so the result may not apply to every patient.",
                landmark: true, recent: true, cite: "P. J. Blankestijn et al., “Effect of hemodiafiltration or hemodialysis on mortality in kidney failure”, New England Journal of Medicine (2023)", doi: "10.1056/NEJMoa2304820", more: &[], ..N },
        ],
    },
    // 10 ────────────────────────────────────────────────────────────────
    Field {
        id: "materials",
        title: "Advanced materials & energy membranes",
        tagline: "From track-etched pores to MOFs and lithium sieves",
        overview: "New materials keep moving the limits. Nuclear tracks give perfectly straight pores. Fuel-cell and \
flow-battery membranes carry protons and ions for clean energy. Carbon nanotubes and graphene give channels one \
molecule wide, and metal–organic frameworks, honoured with the 2025 Nobel Prize, give crystalline pores tuned atom \
by atom. The latest target is separating ions of nearly the same size, such as lithium from magnesium.",
        driving_force: "Depends on the use: pressure, concentration or electrical potential.",
        applications: "Fuel cells, electrolysers, flow batteries, lithium extraction, precise molecular sieving.",
        numbers: &[
            num("Working temperature of a proton-exchange membrane fuel cell", "About 80 °C", "US Department of Energy", "https://www.energy.gov/eere/fuelcells/types-fuel-cells"),
            num("Thickness of Nafion membranes", "25 µm (Nafion 211) to 183 µm (Nafion 117)", "Open-access study (2022)", "https://pmc.ncbi.nlm.nih.gov/articles/PMC9028467"),
            num("Typical material for fuel-cell membranes", "Nafion, a fluorinated polymer carrying sulfonic acid groups", "Review in Membranes (2021)", "https://doi.org/10.3390/membranes11030198"),
            num("Surface inside a couple of grams of MOF-5", "As big as a football pitch", "NobelPrize.org", "https://www.nobelprize.org/prizes/chemistry/2025/popular-information/"),
        ],
        hue: 45,
        nodes: &[
            Node { id: "track-etch", title: "Track-etched membranes", year: "1962–1965", y: 1962,
                people: "R. L. Fleischer; P. B. Price; R. M. Walker (GE)",
                summary: "Heavy charged particles leave damage tracks in thin polymer or mica films, and chemical \
etching turns them into straight, uniform pores. Nuclepore filters followed, and the same method makes single \
nanopores for research.",
                cite: "R. L. Fleischer, P. B. Price, R. M. Walker, “Tracks of charged particles in solids”, Science (1965)", doi: "10.1126/science.149.3682.383", more: &[], ..N },
            Node { id: "pemfc", title: "Proton-exchange membrane fuel cell", year: "1960s", y: 1962,
                people: "Thomas Grubb; Leonard Niedrach (GE)",
                summary: "GE's sulfonated-polymer fuel cell powered NASA's Gemini spacecraft. Later versions with \
Nafion became the PEM fuel cells in today's hydrogen cars, and PEM electrolysers run the same reaction in reverse \
to make hydrogen.",
                cite: "W. T. Grubb, L. W. Niedrach, “Batteries with solid ion-exchange membrane electrolytes”, Journal of the Electrochemical Society (1960)", doi: "10.1149/1.2427622", more: &[], ..N },
            Node { id: "vrfb", title: "Vanadium redox flow battery", year: "1986", y: 1986,
                people: "Maria Skyllas-Kazacos (UNSW)",
                summary: "Two tanks of vanadium solutions are separated by an ion-exchange membrane that lets charge \
balance but stops the electrolytes mixing. The membrane largely sets the battery's efficiency and life.",
                cite: "M. Skyllas-Kazacos et al., “New all-vanadium redox flow cell”, Journal of the Electrochemical Society (1986)", doi: "10.1149/1.2108706", more: &[], ..N },
            Node { id: "cnt", title: "Carbon-nanotube membranes", year: "2006", y: 2006,
                people: "Jason Holt et al. (LLNL)",
                summary: "Water and gases flowed through sub-2 nm carbon nanotubes orders of magnitude faster than \
classical theory predicted, because of their nearly frictionless inner walls.",
                cite: "J. K. Holt et al., “Fast mass transport through sub-2-nanometer carbon nanotubes”, Science (2006)", doi: "10.1126/science.1126298", more: &[], ..N },
            Node { id: "block-copolymer", title: "Block-copolymer membranes", year: "2007", y: 2007,
                people: "Klaus-Viktor Peinemann; Volker Abetz; Peter Simon",
                summary: "Some polymers arrange themselves into regular patterns. Combining this with the ordinary industrial casting \
method gave, in one quick step, a membrane whose top layer is full of evenly sized nanometre pores.",
                cite: "K.-V. Peinemann, V. Abetz, P. F. W. Simon, “Asymmetric superstructure formed in a block copolymer via phase separation”, Nature Materials (2007)", doi: "10.1038/nmat2038", more: &[], ..N },
            Node { id: "aquaporin-z", title: "Aquaporins built into polymers", year: "2007", y: 2007,
                people: "Manish Kumar; Wolfgang Meier et al.",
                summary: "Placing the bacterial water channel Aquaporin Z in the walls of polymer bubbles made them up to about 800 \
times more permeable to water, while salt, urea and glucose stayed out. It showed that a protein from nature could be put to work in a man-made membrane.",
                cite: "M. Kumar et al., “Highly permeable polymeric membranes based on the incorporation of the functional water channel protein Aquaporin Z”, PNAS (2007)", doi: "10.1073/pnas.0708762104", more: &[], ..N },
            Node { id: "go", title: "Graphene-oxide membranes", year: "2012 / 2014", y: 2012,
                people: "Rahul Nair, Andre Geim et al.",
                summary: "Stacked graphene-oxide sheets were helium-tight yet let water vapour through unimpeded (2012). \
Two years later the same group showed that their capillaries sieve out ions larger than about 0.45 nm.",
                cite: "R. R. Nair et al., “Unimpeded permeation of water through helium-leak–tight graphene-based membranes”, Science (2012)", doi: "10.1126/science.1211694", more: &[("R. K. Joshi et al., “Precise and ultrafast molecular sieving through graphene oxide membranes”, Science (2014)", "https://doi.org/10.1126/science.1245711")], ..N },
            Node { id: "np-graphene", title: "Nanoporous single-layer graphene", year: "2015", y: 2015,
                people: "Sumedh Surwade, Shannon Mahurin et al. (ORNL)",
                summary: "Pores etched into one-atom-thick graphene rejected almost all salt while passing water \
rapidly. It was the first experimental desalination with a single atomic layer.",
                cite: "S. P. Surwade et al., “Water desalination using nanoporous single-layer graphene”, Nature Nanotechnology (2015)", doi: "10.1038/nnano.2015.37", more: &[], ..N },
            Node { id: "pap-membrane", title: "Hydroxide-exchange membranes", year: "2019", y: 2019,
                people: "Junhua Wang; Yushan Yan et al. (Delaware)",
                summary: "These membranes carry hydroxide ions instead of protons, so fuel cells can use less platinum. A new polymer \
without weak ether bonds ran for 300 hours at 95 °C, a severe test for this kind of membrane.",
                cite: "J. Wang et al., “Poly(aryl piperidinium) membranes and ionomers for hydroxide exchange membrane fuel cells”, Nature Energy (2019)", doi: "10.1038/s41560-019-0372-8", more: &[], ..N },
            Node { id: "mof-nobel", title: "Nobel Prize for MOFs", year: "2025", y: 2025,
                people: "Susumu Kitagawa; Richard Robson; Omar M. Yaghi",
                summary: "The 2025 Nobel Prize in Chemistry honoured the development of metal–organic frameworks: \
crystals of metal nodes linked by organic molecules, full of designable cavities. Tens of thousands now exist for \
gas storage, capture and separation.",
                why: "MOFs give membrane scientists pores of exactly chosen size and chemistry. The Nobel recognised \
the materials platform behind many of the most selective gas and ion membranes being developed.",
                landmark: true, recent: true, cite: "B. F. Hoskins, R. Robson, “Infinite polymeric frameworks consisting of three dimensionally linked rod-like segments”, JACS (1989), the founding paper", doi: "10.1021/ja00197a079", more: &[("O. M. Yaghi et al., “Reticular synthesis and the design of new materials”, Nature (2003)", "https://doi.org/10.1038/nature01650"), ("S. Kitagawa et al., “Functional porous coordination polymers”, Angewandte Chemie (2004)", "https://doi.org/10.1002/anie.200300610"), ("NobelPrize.org: Chemistry 2025", "https://www.nobelprize.org/prizes/chemistry/2025/summary/")], ..N },
            Node { id: "mof-membrane", title: "Scalable quasi-pure MOF membranes", year: "2026", y: 2026,
                people: "KAUST & HKUST (Guangzhou) teams",
                summary: "A 2026 Nature paper reported MOF membranes that are almost pure MOF, not MOF particles in a \
polymer, and that can be made at scale for energy-efficient gas separations.",
                why: "MOF membranes have shown excellent selectivity for years but have been hard to make large and \
defect-free. Scalable fabrication is what could carry them from papers into plants.",
                recent: true, cite: "Song et al., “Scalable quasi-pure MOF membranes for energy-efficient gas separations”, Nature (2026)", doi: "10.1038/s41586-026-10655-9", more: &[], ..N },
            Node { id: "lithium", title: "Li⁺/Mg²⁺ sieving membranes", year: "2026", y: 2026,
                people: "Several groups (Nature Communications, Nature Chemical Engineering)",
                summary: "New membranes with precisely cross-linked pores separate lithium from magnesium in salt-lake \
brines, which is hard because the two ions are almost the same size. Some systems report Li⁺/Mg²⁺ selectivity above \
600 in real brine and go on to make battery-grade lithium carbonate.",
                why: "Demand for lithium is rising with electric vehicles and grid batteries. Membrane-based direct \
lithium extraction could replace huge evaporation ponds with compact plants that use less water and land.",
                landmark: true, recent: true, cite: "Luo et al., “Simultaneous lithium extraction and magnesium valorization from brine via separation−dissociation bifunctional membranes”, Nature Chemical Engineering (2026)", doi: "10.1038/s44286-026-00467-z", more: &[("Wang et al., “Scalable crosslinking-regulated membranes with ultra-high Li⁺/Mg²⁺ selectivity for lithium recovery from brines”, Nature Communications (2026)", "https://doi.org/10.1038/s41467-026-79061-z")], ..N },
        ],
    },
];


pub struct Found {
    pub field: &'static Field,
    pub node: Option<&'static Node>,
}

/// Look up a field or a discovery by id.
pub fn find(id: &str) -> Option<Found> {
    for f in FIELDS {
        if f.id == id {
            return Some(Found { field: f, node: None });
        }
        for n in f.nodes {
            if n.id == id {
                return Some(Found { field: f, node: Some(n) });
            }
        }
    }
    None
}

pub fn all_nodes() -> impl Iterator<Item = (&'static Field, &'static Node)> {
    FIELDS.iter().flat_map(|f| f.nodes.iter().map(move |n| (f, n)))
}
