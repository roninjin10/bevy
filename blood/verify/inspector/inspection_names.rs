use disqualified::ShortName;
use std::io::Write;
use strsim::jaro_winkler;

type Entity = u8;
type EntityLabel = String;
include!("../../.blood/reference/inspection_names.rs");

fn main() -> std::io::Result<()> {
    let names = ["Health","Hero","Héro","Héros","Camera3d","camERA3D","game::Wrap<ui::Rect>","game::player::Hero","HealthPool","HealthBar","  Score  ","Σ","雪","雪山","🌙","🌙🌙","PointLight","AmbientLight","Sun","a","b","c","Ctrl","CtrlLeft","KeyA","KeyB","ArrowLeft","ArrowRight","ui::Node","Button","Star",""];
    let queries = ["hero","héRo","HEALTH","heaL","healt pool","halth","camra3d"," Camera ","wrap<rect>","Rect"," score  ","σ","雪","山","雪山🌙","🌙","🌙🌙","light","pointlight","ambintlight","a","d","ab","ctrl","ctrlleft","key","arrow","array","nod","BUTTON","stra",""];
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for shift in 0..names.len() {
        let labels: Vec<_> = (0..names.len()).map(|i| {
            let j = (i + shift) % names.len();
            (names[j].to_owned(), j as u8)
        }).collect();
        for q in queries {
            for threshold in [0.0, 0.7, 0.9, 1.01] {
                let results = fuzzy_match_entity_label(&labels, q, threshold);
                out.write_all(&[results.len() as u8])?;
                for (score, id) in results {
                    out.write_all(&[id])?;
                    out.write_all(&score.to_le_bytes())?;
                }
            }
        }
    }
    out.flush()
}
