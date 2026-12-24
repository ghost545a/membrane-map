//! A short A–Z glossary of the terms used on the map. Each entry can point to
//! the discovery that explains it further.

use web_sys::Element;

use crate::data;
use crate::dom::*;
use crate::drawer;

struct Term {
    name: &'static str,
    text: &'static str,
    /// Id of a related node or field on the map.
    see: &'static str,
}

const fn t(name: &'static str, text: &'static str, see: &'static str) -> Term {
    Term { name, text, see }
}

static TERMS: &[Term] = &[
    t("Concentration polarization", "The build-up of rejected salt or particles in a thin layer at the membrane surface. It lowers the flow and lets more salt through.", "cp"),
    t("Dialysis", "Separation driven only by a concentration difference: small molecules diffuse through the membrane and large ones stay behind.", "graham-dialysis"),
    t("Draw solution", "The concentrated solution that pulls water through the membrane in forward osmosis.", "fo"),
    t("Driving force", "The difference across a membrane that makes something move: pressure, concentration, voltage or temperature.", "theory"),
    t("Electrodialysis", "Moving salt ions through ion-exchange membranes with an electric voltage, which leaves fresher water behind.", "meyer-strauss"),
    t("Flux", "How much passes through each square metre of membrane in a given time, often in litres per square metre per hour.", "sd"),
    t("Fouling", "Unwanted material such as particles, organics or microbes collecting on or in the membrane, so that it works less well.", "cp"),
    t("Hollow fibre", "A membrane shaped as a very thin tube. Thousands fit in one module, which gives a large area in a small space.", "hollow-fibre"),
    t("Interfacial polymerization", "Making a very thin polymer film where two liquids that do not mix meet. Most RO membranes are made this way.", "cadotte"),
    t("Ion-exchange membrane", "A membrane with fixed electric charges. A cation-exchange membrane lets positive ions pass, and an anion-exchange membrane lets negative ones pass.", "iem"),
    t("Module", "The housing that packs membrane area into a usable unit, for example a spiral-wound roll or a bundle of hollow fibres.", "hollow-fibre"),
    t("Osmosis", "The flow of water through a membrane towards the side with more dissolved salt or sugar.", "nollet"),
    t("Osmotic pressure", "The pressure needed to stop osmosis. Reverse osmosis has to push harder than this.", "vanthoff"),
    t("Permeability", "How easily a substance passes through a membrane material, whatever its thickness. Permeance is the value for a real membrane of a given thickness.", "robeson"),
    t("Permeate and retentate", "The permeate is what passes through the membrane. The retentate, or concentrate, is what stays behind.", "pressure"),
    t("Permselectivity", "How well an ion-exchange membrane passes ions of one charge and blocks those of the other. A perfect membrane scores 100%.", "donnan"),
    t("Power density", "In osmotic power, the electricity made per square metre of membrane, in watts per square metre.", "blue-energy"),
    t("Recovery", "The share of the feed water that ends up as product. A recovery of 50% turns two litres of seawater into one litre of fresh water.", "pressure"),
    t("Rejection", "The share of a dissolved substance that the membrane holds back. At 99% salt rejection, 1% of the feed's salt concentration reaches the product.", "loeb-sourirajan"),
    t("Scaling", "Fouling by minerals such as calcium carbonate or gypsum, which crystallise on the membrane when the water becomes too concentrated.", "edr"),
    t("Selectivity", "How much better a membrane passes one substance than another. A CO₂/CH₄ selectivity of 30 means CO₂ passes 30 times more easily than methane.", "robeson"),
    t("Thin-film composite", "A membrane made of layers: an extremely thin selective film on a porous support that gives it strength.", "cadotte"),
];

pub fn render() -> Element {
    let s = el("section", "glossary");
    attr(&s, "id", "glossary");
    attr(&s, "aria-labelledby", "gl-title");

    let h = text_el("h2", "", "Glossary");
    attr(&h, "id", "gl-title");
    append(&s, &h);
    append(&s, &text_el("p", "gl-lede", "The words that come up most on this map, in plain language."));

    let list = el("dl", "gl-list");
    for term in TERMS {
        let row = el("div", "gl-item");
        append(&row, &text_el("dt", "", term.name));
        let dd = text_el("dd", "", term.text);
        if let Some(found) = data::find(term.see) {
            let title = found.node.map_or(found.field.title, |n| n.title);
            let b = text_el("button", "gl-see", &format!("See: {title}"));
            attr(&b, "type", "button");
            let id = term.see;
            on(&b, "click", move |_| drawer::go(id));
            append(&dd, &b);
        }
        append(&row, &dd);
        append(&list, &row);
    }
    append(&s, &list);

    let src = text_el("p", "gl-src", "Worded for this site. Formal definitions: W. J. Koros, Y. H. Ma, T. Shimidzu, “Terminology for membranes and membrane processes” (IUPAC), Pure and Applied Chemistry (1996), ");
    let a = text_el("a", "", "doi:10.1351/pac199668071479");
    attr(&a, "href", "https://doi.org/10.1351/pac199668071479");
    attr(&a, "target", "_blank");
    attr(&a, "rel", "noopener");
    append(&src, &a);
    append(&s, &src);
    s
}
