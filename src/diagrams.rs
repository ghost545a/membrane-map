//! One simple schematic per field, drawn for this site (no outside artwork).
//! They are static SVG strings styled from CSS (`.dg-svg …` in map.css), so
//! they follow the page's light/dark colours and the field's hue (`--h`).

pub struct Diagram {
    pub label: &'static str,
    pub caption: &'static str,
    pub height: u16,
    body: fn() -> String,
}

impl Diagram {
    /// The full `<svg>` markup.
    pub fn svg(&self) -> String {
        format!(
            r#"<svg class="dg-svg" viewBox="0 0 400 {h}" role="img" aria-label="{label}"><defs>{MARKERS}</defs>{body}</svg>"#,
            h = self.height,
            label = self.label,
            body = (self.body)(),
        )
    }
}

const MARKERS: &str = r#"<marker id="dga" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="4.5" markerHeight="4.5" orient="auto-start-reverse"><path d="M0 0L10 5L0 10z" class="mk"/></marker><marker id="dgb" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="4.5" markerHeight="4.5" orient="auto-start-reverse"><path d="M0 0L10 5L0 10z" class="mk2"/></marker><marker id="dgc" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="4.5" markerHeight="4.5" orient="auto-start-reverse"><path d="M0 0L10 5L0 10z" class="mkc"/></marker><marker id="dgd" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="4.5" markerHeight="4.5" orient="auto-start-reverse"><path d="M0 0L10 5L0 10z" class="mka"/></marker>"#;

pub fn for_field(id: &str) -> Option<&'static Diagram> {
    DIAGRAMS.iter().find(|(f, _)| *f == id).map(|(_, d)| d)
}

static DIAGRAMS: &[(&str, Diagram)] = &[
    ("foundations", Diagram {
        label: "Osmosis in a U-tube: water crosses a membrane into the salt solution, whose level rises",
        caption: "Osmosis: water crosses the membrane into the salt solution until the extra height (the osmotic pressure) stops it. van 't Hoff showed this pressure follows π = cRT.",
        height: 240,
        body: osmosis,
    }),
    ("theory", Diagram {
        label: "Solution–diffusion compared with pore flow",
        caption: "Two models of transport. In solution–diffusion, water dissolves in a dense film and the concentration falls across it. In pore flow, water is pushed through tiny pores and the pressure falls along them. Which one describes RO has been debated since 2023.",
        height: 236,
        body: theory,
    }),
    ("pressure", Diagram {
        label: "Reverse osmosis: pressurised seawater flows along a membrane, fresh water passes through",
        caption: "Reverse osmosis: pressure higher than the osmotic pressure pushes water out of seawater through the membrane. Salt stays behind and leaves with the brine.",
        height: 206,
        body: reverse_osmosis,
    }),
    ("electro", Diagram {
        label: "Electrodialysis stack with alternating cation- and anion-exchange membranes",
        caption: "Electrodialysis: the current pulls cations (+) toward the cathode and anions (−) toward the anode. Cation-exchange (C) and anion-exchange (A) membranes alternate, so every second channel loses its salt.",
        height: 222,
        body: electrodialysis,
    }),
    ("blue-energy", Diagram {
        label: "Reverse electrodialysis stack: sea and river water in alternate channels drive an electric current",
        caption: "Reverse electrodialysis (RED): sea water and river water flow in alternate channels. Cations cross the C membranes and anions the A membranes, both leaving the sea water. The electrodes turn that ion flow into an electron current that powers the load.",
        height: 236,
        body: red,
    }),
    ("gas", Diagram {
        label: "Gas separation membrane: CO₂ permeates quickly, N₂ is held back",
        caption: "Gas separation: the difference in partial pressure drives each gas through the membrane. CO₂ dissolves and diffuses faster than N₂, so the permeate is rich in CO₂ and the stream that stays behind is rich in N₂.",
        height: 210,
        body: gas,
    }),
    ("osmotic-thermal", Diagram {
        label: "Forward osmosis and membrane distillation side by side",
        caption: "Left: forward osmosis, where a concentrated draw solution pulls water through the membrane with no pump pressure. Right: membrane distillation, where only water vapour passes a water-repellent membrane from the hot side to the cold side.",
        height: 230,
        body: fo_md,
    }),
    ("biological", Diagram {
        label: "Lipid bilayer with an aquaporin water channel and a potassium channel",
        caption: "A cell membrane: a lipid bilayer about 5 nm thick with proteins in it. Aquaporins let water through, and ion channels such as the K⁺ channel let one kind of ion pass.",
        height: 232,
        body: bilayer,
    }),
    ("medical", Diagram {
        label: "Hollow-fibre dialyser: blood inside the fibre, dialysate flowing the other way outside",
        caption: "A dialyser fibre: blood flows inside the hollow fibre and dialysate flows the opposite way outside it. Urea and excess potassium diffuse out through the wall; blood cells and proteins are too big to pass.",
        height: 232,
        body: dialyser,
    }),
    ("materials", Diagram {
        label: "Proton-exchange membrane fuel cell",
        caption: "A proton-exchange membrane fuel cell: hydrogen splits at the anode, protons (H⁺) cross the membrane, electrons go round the outside circuit through the load, and both meet oxygen at the cathode to make water.",
        height: 242,
        body: fuel_cell,
    }),
];

fn osmosis() -> String {
    r#"<path class="fw" d="M100 110V190Q100 210 120 210H200V170H150V110Z"/>
<path class="fs" d="M300 70V190Q300 210 280 210H200V170H250V70Z"/>
<circle class="dot" cx="265" cy="95" r="3"/><circle class="dot" cx="285" cy="122" r="3"/><circle class="dot" cx="262" cy="150" r="3"/><circle class="dot" cx="287" cy="178" r="3"/><circle class="dot" cx="232" cy="196" r="3"/><circle class="dot" cx="268" cy="196" r="3"/>
<path class="ln" d="M100 30V190Q100 210 120 210H280Q300 210 300 190V30M150 30V170H250V30"/>
<line class="mem" x1="200" y1="170" x2="200" y2="210"/>
<path class="arh" d="M168 190H230"/>
<line class="guide" x1="150" y1="110" x2="334" y2="110"/><line class="guide" x1="300" y1="70" x2="334" y2="70"/>
<path class="ln" d="M326 72V108"/>
<text x="340" y="82">osmotic</text><text x="340" y="99">pressure</text><text class="it" x="340" y="128">π = cRT</text>
<text class="ts" x="200" y="160" text-anchor="middle">membrane</text>
<text class="ts" x="125" y="230" text-anchor="middle">pure water</text>
<text class="ts" x="275" y="230" text-anchor="middle">salt solution</text>"#
        .to_string()
}

fn theory() -> String {
    r#"<text class="b" x="97" y="20" text-anchor="middle">Solution–diffusion</text>
<rect class="slab" x="75" y="36" width="45" height="150"/>
<path class="prof" d="M12 60H75L120 160H185"/>
<text class="ts" x="124" y="178">concentration</text>
<path class="arh" d="M14 122H72C88 100 102 144 118 120H184"/>
<text class="ts" x="97" y="206" text-anchor="middle">dissolves, diffuses, leaves</text>
<text class="ts" x="97" y="222" text-anchor="middle">(dense film, no pores)</text>
<line class="guide" x1="200" y1="8" x2="200" y2="228"/>
<text class="b" x="302" y="20" text-anchor="middle">Pore flow</text>
<rect class="slab" x="280" y="36" width="45" height="52"/><rect class="slab" x="280" y="100" width="45" height="38"/><rect class="slab" x="280" y="150" width="45" height="36"/>
<path class="prof" d="M212 60H280L325 160H390"/>
<text class="ts" x="330" y="178">pressure</text>
<path class="arh" d="M212 94H388"/><path class="arh" d="M212 144H388"/>
<text class="ts" x="302" y="206" text-anchor="middle">pushed through pores</text>
<text class="ts" x="302" y="222" text-anchor="middle">(pressure drops inside)</text>"#
        .to_string()
}

fn reverse_osmosis() -> String {
    r#"<rect class="fs" x="40" y="50" width="320" height="65"/>
<rect class="fw" x="40" y="125" width="320" height="50"/>
<line class="memd" x1="40" y1="120" x2="360" y2="120"/>
<circle class="dot" cx="70" cy="64" r="3"/><circle class="dot" cx="96" cy="102" r="3"/><circle class="dot" cx="158" cy="63" r="3"/><circle class="dot" cx="172" cy="104" r="3"/><circle class="dot" cx="232" cy="66" r="3"/><circle class="dot" cx="248" cy="104" r="3"/><circle class="dot" cx="306" cy="62" r="3"/><circle class="dot" cx="318" cy="103" r="3"/><circle class="dot" cx="340" cy="68" r="3"/><circle class="dot" cx="345" cy="100" r="3"/>
<path class="ar" d="M14 82H386"/>
<path class="arh" d="M125 92V150"/><path class="arh" d="M205 92V150"/><path class="arh" d="M285 92V150"/>
<path class="arh" d="M300 166H388"/>
<path class="ar thick" d="M200 4V42"/>
<text x="210" y="24">pressure ΔP &gt; osmotic Δπ</text>
<text class="ts" x="40" y="44">seawater in</text>
<text class="ts" x="360" y="44" text-anchor="end">brine out</text>
<text class="ts hue" x="48" y="139">membrane</text>
<text class="ts" x="200" y="196" text-anchor="middle">fresh water (permeate)</text>"#
        .to_string()
}

/// Shared stack drawing for electrodialysis (ED) and reverse electrodialysis (RED).
fn stack(top: i32, fills: [&str; 4], labels: [&str; 4]) -> String {
    let y0 = top;
    let y1 = top + 150;
    let mut s = String::new();
    for (i, x) in [90, 145, 200, 255].iter().enumerate() {
        s.push_str(&format!(r#"<rect class="{}" x="{x}" y="{y0}" width="55" height="150"/>"#, fills[i]));
    }
    s.push_str(&format!(
        r#"<rect class="elec" x="34" y="{y0}" width="12" height="150" rx="3"/><rect class="elec" x="354" y="{y0}" width="12" height="150" rx="3"/>"#
    ));
    for (x, c) in [(90, "C"), (145, "A"), (200, "C"), (255, "A"), (310, "C")] {
        let cls = if c == "C" { "cem" } else { "aem" };
        s.push_str(&format!(
            r#"<line class="{cls}" x1="{x}" y1="{y0}" x2="{x}" y2="{y1}"/><text class="b" x="{x}" y="{}" text-anchor="middle">{c}</text>"#,
            y0 - 8
        ));
    }
    let yc = y0 + 55;
    let ya = y0 + 105;
    // Cations move right through C membranes, anions left through A membranes.
    for cx in [166, 276] {
        s.push_str(&format!(
            r#"<path class="arc" d="M{} {yc}H{}"/><circle class="cat" cx="{cx}" cy="{yc}" r="8"/><text class="ion" x="{cx}" y="{}" text-anchor="middle">+</text>"#,
            cx + 9,
            cx + 60,
            yc + 4
        ));
        let ax = cx + 12;
        s.push_str(&format!(
            r#"<path class="ara" d="M{} {ya}H{}"/><circle class="an" cx="{ax}" cy="{ya}" r="8"/><text class="ion" x="{ax}" y="{}" text-anchor="middle">−</text>"#,
            ax - 9,
            ax - 60,
            ya + 4
        ));
    }
    let yl = y1 + 18;
    for (i, x) in [117, 172, 227, 282].iter().enumerate() {
        s.push_str(&format!(r#"<text class="ts" x="{x}" y="{yl}" text-anchor="middle">{}</text>"#, labels[i]));
    }
    s.push_str(&format!(
        r#"<text class="ts" x="40" y="{yl}" text-anchor="middle">anode</text><text class="ts" x="360" y="{yl}" text-anchor="middle">cathode</text>"#
    ));
    s
}

fn electrodialysis() -> String {
    let mut s = stack(40, ["fs", "fw", "fs", "fw"], ["conc.", "dilute", "conc.", "dilute"]);
    s.push_str(r#"<text class="b" x="40" y="32" text-anchor="middle">+</text><text class="b" x="360" y="32" text-anchor="middle">−</text>"#);
    s
}

fn red() -> String {
    let mut s = stack(62, ["fw", "fs", "fw", "fs"], ["river", "sea", "river", "sea"]);
    s.push_str(
        r#"<path class="ln" d="M40 62V24H180M220 24H360V62"/>
<rect class="load" x="180" y="13" width="40" height="22" rx="5"/><text class="ts" x="200" y="28" text-anchor="middle">load</text>
<path class="ar" d="M96 24H150"/><text class="ts" x="118" y="16">e⁻</text>
<path class="ar" d="M250 24H304"/><text class="ts" x="272" y="16">e⁻</text>"#,
    );
    s
}

fn gas() -> String {
    r#"<rect class="fn" x="40" y="50" width="320" height="65"/>
<rect class="fp" x="40" y="125" width="320" height="50"/>
<line class="memd" x1="40" y1="120" x2="360" y2="120"/>
<circle class="slow" cx="70" cy="64" r="6"/><circle class="slow" cx="150" cy="63" r="6"/><circle class="slow" cx="168" cy="103" r="6"/><circle class="slow" cx="236" cy="104" r="6"/><circle class="slow" cx="250" cy="64" r="6"/><circle class="slow" cx="300" cy="63" r="6"/><circle class="slow" cx="330" cy="104" r="6"/><circle class="slow" cx="345" cy="64" r="6"/>
<circle class="fast" cx="100" cy="64" r="4"/><circle class="fast" cx="200" cy="62" r="4"/>
<circle class="fast" cx="120" cy="98" r="4"/><circle class="fast" cx="200" cy="98" r="4"/><circle class="fast" cx="280" cy="98" r="4"/>
<path class="ar" d="M14 82H386"/>
<path class="arh" d="M120 105V144"/><path class="arh" d="M200 105V144"/><path class="arh" d="M280 105V144"/>
<circle class="fast" cx="80" cy="150" r="4"/><circle class="fast" cx="160" cy="160" r="4"/><circle class="fast" cx="240" cy="152" r="4"/><circle class="fast" cx="320" cy="140" r="4"/>
<text class="ts" x="40" y="44">flue gas in (CO₂ + N₂)</text>
<text class="ts" x="360" y="44" text-anchor="end">N₂-rich out</text>
<text class="ts" x="354" y="168" text-anchor="end">CO₂-rich permeate</text>
<circle class="fast" cx="106" cy="196" r="4"/><text class="ts" x="116" y="200">CO₂ passes fast</text>
<circle class="slow" cx="236" cy="196" r="6"/><text class="ts" x="248" y="200">N₂ is held back</text>"#
        .to_string()
}

fn fo_md() -> String {
    r#"<text class="b" x="97" y="20" text-anchor="middle">Forward osmosis</text>
<rect class="fw" x="10" y="36" width="87" height="140"/>
<rect class="fs" x="97" y="36" width="88" height="140"/>
<circle class="dot" cx="122" cy="58" r="3"/><circle class="dot" cx="164" cy="72" r="3"/><circle class="dot" cx="126" cy="110" r="3"/><circle class="dot" cx="170" cy="112" r="3"/><circle class="dot" cx="150" cy="160" r="3"/><circle class="dot" cx="116" cy="156" r="3"/>
<line class="mem" x1="97" y1="36" x2="97" y2="176"/>
<path class="arh" d="M40 88H150"/><path class="arh" d="M40 134H150"/>
<text class="ts" x="53" y="194" text-anchor="middle">feed water</text>
<text class="ts" x="141" y="194" text-anchor="middle">draw solution</text>
<text class="ts" x="97" y="216" text-anchor="middle">no pump pressure</text>
<line class="guide" x1="200" y1="8" x2="200" y2="222"/>
<text class="b" x="302" y="20" text-anchor="middle">Membrane distillation</text>
<rect class="hot" x="214" y="36" width="86" height="140"/>
<rect class="fw" x="300" y="36" width="88" height="140"/>
<circle class="dot" cx="236" cy="60" r="3"/><circle class="dot" cx="270" cy="70" r="3"/><circle class="dot" cx="232" cy="150" r="3"/><circle class="dot" cx="276" cy="160" r="3"/>
<line class="hp" x1="300" y1="36" x2="300" y2="176"/>
<path class="arv" d="M244 92H356"/><path class="arv" d="M244 128H356"/>
<text class="ts" x="324" y="112">vapour</text>
<text class="ts" x="257" y="194" text-anchor="middle">hot salty water</text>
<text class="ts" x="344" y="194" text-anchor="middle">cold fresh water</text>
<text class="ts" x="302" y="216" text-anchor="middle">water-repellent membrane</text>"#
        .to_string()
}

fn bilayer() -> String {
    let mut s = String::new();
    let mut x = 12;
    while x <= 388 {
        let in_protein = (104..=176).contains(&x) || (234..=306).contains(&x);
        if !in_protein {
            for (yh, yt0, yt1) in [(86, 92, 117), (154, 148, 123)] {
                s.push_str(&format!(
                    r#"<line class="tail" x1="{a}" y1="{yt0}" x2="{a}" y2="{yt1}"/><line class="tail" x1="{b}" y1="{yt0}" x2="{b}" y2="{yt1}"/><circle class="head" cx="{x}" cy="{yh}" r="6"/>"#,
                    a = x - 2,
                    b = x + 2
                ));
            }
        }
        x += 16;
    }
    s.push_str(
        r#"<rect class="prot" x="112" y="66" width="24" height="108" rx="9"/><rect class="prot" x="144" y="66" width="24" height="108" rx="9"/>
<rect class="prot" x="242" y="66" width="24" height="108" rx="9"/><rect class="prot" x="274" y="66" width="24" height="108" rx="9"/>
<path class="arh both" d="M140 46V194"/>
<path class="arc" d="M270 196V44"/>
<text class="ts" x="148" y="52">H₂O</text>
<text class="ts" x="278" y="52">K⁺</text>
<text class="ts" x="8" y="40">outside the cell</text>
<text class="ts" x="8" y="198">inside the cell</text>
<text class="ts" x="392" y="62" text-anchor="end">lipid bilayer</text>
<text class="ts" x="140" y="222" text-anchor="middle">aquaporin (water)</text>
<text class="ts" x="270" y="222" text-anchor="middle">K⁺ channel</text>"#,
    );
    s
}

fn dialyser() -> String {
    r#"<rect class="fw" x="20" y="30" width="360" height="160" rx="16"/>
<rect class="blood" x="20" y="90" width="360" height="50"/>
<line class="mem" x1="20" y1="90" x2="380" y2="90"/><line class="mem" x1="20" y1="140" x2="380" y2="140"/>
<ellipse class="rbc" cx="60" cy="104" rx="10" ry="5"/><ellipse class="rbc" cx="96" cy="127" rx="10" ry="5"/><ellipse class="rbc" cx="150" cy="104" rx="10" ry="5"/><ellipse class="rbc" cx="310" cy="127" rx="10" ry="5"/><ellipse class="rbc" cx="350" cy="104" rx="10" ry="5"/>
<path class="ar" d="M30 115H372"/>
<path class="ar" d="M360 58H40"/><path class="ar" d="M360 172H40"/>
<circle class="dot" cx="200" cy="102" r="3"/><path class="ard" d="M200 97V70"/>
<circle class="dot" cx="240" cy="128" r="3"/><path class="ard" d="M240 133V160"/>
<circle class="dot" cx="270" cy="102" r="3"/><path class="ard" d="M270 97V70"/>
<text class="ts" x="200" y="48" text-anchor="middle">dialysate</text>
<text class="ts" x="200" y="186" text-anchor="middle">dialysate</text>
<text class="ts" x="20" y="210">blood in →</text>
<text class="ts" x="380" y="210" text-anchor="end">→ cleaned blood out</text>
<text class="ts" x="200" y="228" text-anchor="middle">urea and K⁺ diffuse out through the fibre wall</text>"#
        .to_string()
}

fn fuel_cell() -> String {
    r#"<path class="ln" d="M115 70V24H180M220 24H285V70"/>
<rect class="load" x="180" y="13" width="40" height="22" rx="5"/><text class="ts" x="200" y="28" text-anchor="middle">load</text>
<path class="ar" d="M126 24H170"/><text class="ts" x="140" y="16">e⁻</text>
<path class="ar" d="M230 24H274"/><text class="ts" x="244" y="16">e⁻</text>
<rect class="elec" x="95" y="70" width="40" height="130" rx="4"/>
<rect class="slab" x="180" y="70" width="40" height="130"/>
<rect class="elec" x="265" y="70" width="40" height="130" rx="4"/>
<path class="arc" d="M145 114H254"/><path class="arc" d="M145 156H254"/>
<text class="ts" x="150" y="106">H⁺</text><text class="ts" x="150" y="148">H⁺</text>
<path class="ar" d="M20 135H88"/><text class="b" x="20" y="126">H₂</text>
<path class="ar" d="M380 108H312"/><text class="b" x="380" y="100" text-anchor="end">O₂</text>
<path class="ar" d="M312 165H380"/><text class="b" x="380" y="186" text-anchor="end">H₂O</text>
<text class="ts" x="115" y="216" text-anchor="middle">anode</text>
<text class="ts" x="200" y="216" text-anchor="middle">membrane</text>
<text class="ts" x="285" y="216" text-anchor="middle">cathode</text>
<text class="ts" x="96" y="236" text-anchor="middle">H₂ → 2H⁺ + 2e⁻</text>
<text class="ts" x="296" y="236" text-anchor="middle">½O₂ + 2H⁺ + 2e⁻ → H₂O</text>"#
        .to_string()
}
