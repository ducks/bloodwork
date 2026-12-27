use super::*;
use std::collections::BTreeSet;
pub const REVISIONS: [&str; 4] = ["E22", "E23", "E24", "E25"];

pub type Files = BTreeMap<String, String>;
#[derive(Serialize, Clone)]
pub struct Model {
    pub schema: u8,
    pub seed: u64,
    pub topology: String,
    pub modules: usize,
    pub functions: usize,
    pub edges: Vec<Vec<usize>>,
    pub dependents: Vec<usize>,
    pub graph: V,
}
fn closure(g: &[Vec<usize>]) -> Vec<usize> {
    let mut seen = vec![usize::MAX; g.len()];
    (0..g.len())
        .map(|i| {
            let mut count = 0;
            let mut stack = g[i].clone();
            while let Some(x) = stack.pop() {
                if seen[x] != i {
                    seen[x] = i;
                    count += 1;
                    stack.extend(&g[x])
                }
            }
            count
        })
        .collect()
}
pub fn edges(t: &str, n: usize, mut seed: u64) -> Result<Vec<Vec<usize>>> {
    let mut g = vec![vec![]; n];
    for (i, v) in g.iter_mut().enumerate().skip(1) {
        *v = match t {
            "capillary" => vec![],
            "artery" => vec![i - 1],
            "circulation" => vec![(i - 1) / 2],
            "heart" => vec![0],
            "branching" => {
                if i % 4 == 0 {
                    vec![]
                } else {
                    vec![i - 1]
                }
            }
            "diamond" => match i % 3 {
                0 => vec![i - 2, i - 1],
                k => vec![i - k],
            },
            "vascular" => {
                let mut s = BTreeSet::new();
                for _ in 0..=i % 4 {
                    seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    s.insert((seed >> 32) as usize % i);
                }
                s.into_iter().collect()
            }
            "congestion" => (i.saturating_sub(8)..i).collect(),
            _ => bail!("unknown topology"),
        }
    }
    Ok(g)
}
impl Model {
    pub fn new(t: &str, n: usize, f: usize, seed: u64) -> Result<Self> {
        ensure!(
            (2..=25001).contains(&n) && (1..=512).contains(&f),
            "invalid dimensions"
        );
        let edges = edges(t, n, seed)?;
        let mut rev = vec![vec![]; n];
        let mut depth = vec![0; n];
        for (i, v) in edges.iter().enumerate() {
            for &j in v {
                rev[j].push(i);
                depth[i] = depth[i].max(depth[j] + 1)
            }
        }
        let count: usize = edges.iter().map(Vec::len).sum();
        let graph = json!({"nodes":n,"edges":count,"depth":depth.iter().max(),"mean_in":count as f64/n as f64,"mean_out":count as f64/n as f64,"max_in":rev.iter().map(Vec::len).max(),"max_out":edges.iter().map(Vec::len).max(),"dependencies":closure(&edges)});
        Ok(Self {
            schema: 1,
            seed,
            topology: t.into(),
            modules: n,
            functions: f,
            dependents: closure(&rev),
            edges,
            graph,
        })
    }
    pub fn target(&self, key: &str) -> Result<usize> {
        let n = self.modules;
        let mut incoming = vec![0; n];
        for &j in self.edges.iter().flatten() {
            incoming[j] += 1
        }
        Ok(match key {
            "root" => 0,
            "leaf" => n - 1,
            "middle" => n / 2,
            "random" => self.seed as usize % n,
            "hub" => incoming
                .iter()
                .position(|x| Some(x) == incoming.iter().max())
                .unwrap(),
            "low" => incoming.iter().enumerate().min_by_key(|p| p.1).unwrap().0,
            _ => {
                let p = key.trim_end_matches('%').parse::<usize>()?;
                ensure!(p <= 100, "target percentage");
                (0..n)
                    .min_by_key(|&i| ((self.dependents[i] + 1) * 100).abs_diff(n * p))
                    .unwrap()
            }
        })
    }
    pub fn dot(&self) -> String {
        let mut s = String::from("digraph pressure {\n");
        for (i, v) in self.edges.iter().enumerate() {
            s += &format!("m{i};\n");
            for j in v {
                s += &format!("m{i} -> m{j};\n")
            }
        }
        s + "}\n"
    }
    pub fn render(
        &self,
        lang: &str,
        edit: &str,
        target: usize,
        round: usize,
    ) -> Result<(Files, V)> {
        self.render_grouped(lang, edit, target, round, None, None)
    }
    pub fn render_grouped(
        &self,
        lang: &str,
        edit: &str,
        target: usize,
        round: usize,
        groups: Option<usize>,
        enum_users: Option<u16>,
    ) -> Result<(Files, V)> {
        if let Some(count) = enum_users {
            ensure!(
                self.modules == 96 && groups == Some(96) && (1..=96).contains(&count),
                "invalid enum user count"
            );
        }
        if let Some(g) = groups {
            ensure!(
                matches!(edit, "ordered" | "reverse")
                    && matches!(g, 4 | 96)
                    && matches!(self.modules, 4 | 96),
                "unsupported test grouping"
            );
        }
        if matches!(edit, "E11" | "E12") {
            let n = if edit == "E11" {
                self.modules + 1
            } else {
                self.modules - 1
            };
            return Self::new(&self.topology, n, self.functions, self.seed)?
                .render(lang, "E00", 0, 0);
        }
        let rust = lang == "rust";
        let repair = matches!(edit, "ordered" | "reverse" | "wrong-fix" | "fixed");
        let enum_docs = edit == "E26" || repair;
        ensure!(
            !enum_docs || (!rust && self.topology == "heart" && target == 0),
            "E26 requires the Blood heart hub"
        );
        let ext = if rust { "rs" } else { "blood" };
        let sep = if rust { "::" } else { "." };
        let root = if rust { "crate" } else { "probe" };
        let semi = if rust { ";" } else { "" };
        let mut files = Files::new();
        let mut main = String::new();
        if rust {
            files.insert("Cargo.toml".into(),"[package]\nname=\"probe\"\nversion=\"0.1.0\"\nedition=\"2024\"\n[[bin]]\nname=\"probe\"\npath=\"main.rs\"\n[workspace]\n".into());
            for i in 0..self.modules {
                main += &format!("mod m{i};\n")
            }
            main += "fn main() {\n";
        } else {
            files.insert(
                "package.blood".into(),
                "Package { name: \"probe\", entry: \"probe.main\" }\n".into(),
            );
            main += "namespace probe\npub fn main() needs { std.sys.Stdio } fails { std.sys.IoError } {\n";
        }
        let mut expected = 0u64;
        let mut scores = vec![];
        let mut tests = 0;
        let tag = |i| if target == i { edit } else { "E00" };
        let path = |i| format!("{root}{sep}m{i}{sep}");
        let call = |i| {
            let p = path(i);
            let symbol = if tag(i) == "E17" { "compute" } else { "score" };
            let field = if tag(i) == "E10" { ", extra: 0" } else { "" };
            let arg = if tag(i) == "E09" { ", 0" } else { "" };
            let value = if matches!(tag(i), "generic-control" | "E18") {
                format!("{p}keep({p}OFFSET)")
            } else {
                format!("{p}OFFSET")
            };
            format!("{p}{symbol}({p}Input {{ value: {value}{field} }}{arg})")
        };
        for (i, deps) in self.edges.iter().enumerate() {
            let e = tag(i);
            let delta = 1 + round as u64 % 1000;
            let offset =
                2 + self.seed.wrapping_add(i as u64) % 191 + if e == "E08" { delta } else { 0 };
            let bias = 1 + if e == "E05" { delta } else { 0 };
            let mut s = if rust {
                String::new()
            } else {
                format!("namespace probe.m{i}\n")
            };
            s += match e {
                "E02" => "   \n",
                "E03" => "// normalize a record\n",
                "E21" => "//  Input offset\n",
                "E04" => "/// Input offset\n",
                _ => "",
            };
            s += &format!("pub const OFFSET: u64 = {offset}{semi}\n");
            if REVISIONS.contains(&e) {
                let marker = if matches!(e, "E23" | "E25") {
                    "///"
                } else {
                    "// "
                };
                let label = if round == 0 { "A" } else { "B" };
                s += &format!("{marker} Adjustment {label}\n");
                if matches!(e, "E24" | "E25") {
                    s += "pub ";
                } else if !rust {
                    s += "priv ";
                }
            }
            s += &format!("const BIAS: u64 = {bias}{semi}\n");
            if e == "E26" {
                s += &format!(
                    "/// Adjustment revision {round:04}\npub enum Adjustment {{ Fixed, Double }}\n"
                );
            }
            if repair && i == target {
                let variants = if edit == "ordered" {
                    "Fixed, Double"
                } else {
                    "Double, Fixed"
                };
                let cmp = match edit {
                    "wrong-fix" => "Equal",
                    "fixed" => "Greater",
                    _ => "Less",
                };
                s += &format!(
                    "@derive(std.Eq, std.Ord, Copy)\npub enum Adjustment {{ {variants} }}\npriv fn fixed_first() -> bool {{\n    std.Ord.cmp(Adjustment.Fixed, Adjustment.Double) is .{cmp}\n}}\ntest \"fixed priority\" {{ assert fixed_first() }}\n"
                );
                if enum_users.is_some() {
                    s += "@derive(std.Eq, std.Ord, Copy)\npub enum Allocation { Fixed, Double }\n";
                }
                tests += 1;
            }
            let extra = if e == "E10" { ", pub extra: u64" } else { "" };
            s += &format!("pub struct Input {{ pub value: u64{extra} }}\n");
            if matches!(e, "generic-control" | "E18") {
                let arg = if rust { "x" } else { "move x" };
                let body = if e == "E18" {
                    format!("let saved = {arg}{semi}\n    saved")
                } else {
                    "x".to_string()
                };
                s += &format!("pub fn keep<T>({arg}: T) -> T {{\n    {body}\n}}\n");
            }
            let mut score = offset;
            for j in 0..self.functions {
                // In the factorial fixture, the same four scoring rules repeat
                // across modules so each logical input keeps its expected value.
                let rule = if groups.is_some() { i % 4 } else { i };
                let factor = 2
                    + (self.seed % 17 + rule as u64 + j as u64) % 13
                    + if j == 0 && matches!(e, "E06" | "E20") {
                        delta
                    } else {
                        0
                    };
                score = (score * factor + bias) % 65521;
                if enum_docs && j == 0 {
                    // 37 is coprime to 96. Spread each nested subset across the
                    // project while keeping the same two hub definitions.
                    let mode = if enum_users.is_some_and(|n| i * 37 % 96 >= usize::from(n)) {
                        "Allocation"
                    } else {
                        "Adjustment"
                    };
                    s += &format!(
                        "fn step0(x: u64) -> u64 {{\n    let mode = if x % 2 == 0 {{ probe.m0.{mode}.Fixed }} else {{ probe.m0.{mode}.Double }}\n    let adjustment: u64 = match mode {{\n        .Fixed => BIAS\n        .Double => BIAS + 1\n    }}\n    (x * {factor} + adjustment) % 65521\n}}\n"
                    );
                    if offset % 2 == 1 {
                        score = (score + 1) % 65521;
                    }
                    continue;
                }
                s += &format!(
                    "fn step{j}(x: u64) -> u64 {{\n    (x * {factor} + BIAS) % 65521\n}}\n"
                );
            }
            let symbol = if e == "E17" { "compute" } else { "score" };
            let param = if e == "E09" { ", shift: u64" } else { "" };
            let field = match e {
                "E10" => " + input.extra",
                "E09" => " + shift",
                _ => "",
            };
            s += &format!(
                "pub fn {symbol}(input: Input{param}) -> u64 {{\n    let x0 = input.value{field}{semi}\n"
            );
            for j in 0..self.functions {
                s += &format!("    let x{} = step{j}(x{j}){semi}\n", j + 1)
            }
            let add = if e == "E07" { delta } else { 0 };
            score += add;
            let body = match e {
                "E15" => "\"wrong\"".to_string(),
                "unknown" => "missing_name".into(),
                "arity" => "step0()".into(),
                "mutant" => format!("x{} + 1", self.functions),
                _ => format!("x{} + {add}", self.functions),
            };
            s += &format!("    {body}\n}}\n");
            scores.push(score);
            let mut value = score;
            let mut expr = call(i);
            for &j in deps {
                value += scores[j];
                expr += " + ";
                expr += &call(j)
            }
            s += &format!("pub fn total() -> u64 {{\n    {expr}\n}}\n");
            expected += value;
            main += &format!("    let y{i} = {}total(){semi}\n", path(i));
            let cases = if groups.is_some() {
                0
            } else {
                1 + usize::from(e == "E13")
            };
            for k in 0..cases {
                let op = if e == "E14" { " + 1" } else { "" };
                s += &if rust {
                    format!(
                        "#[test]\nfn case{i}_{k}() {{ assert_eq!(total(){op}, {value}u64{op}); }}\n"
                    )
                } else {
                    format!("test \"case{i}_{k}\" {{ assert total(){op} == {value}u64{op} }}\n")
                };
                tests += 1;
            }
            files.insert(format!("m{i}.{ext}"), s);
        }
        let sum = (0..self.modules)
            .map(|i| format!("y{i}"))
            .collect::<Vec<_>>()
            .join(" + ");
        main += &format!("    let answer = {sum}{semi}\n");
        main += if rust {
            "    println!(\"{answer}\");\n}\n"
        } else {
            "    std.sys.Stdio.write_out(std.json.encode(answer))?\n}\n"
        };
        if let Some(g) = groups {
            let width = 96 / g;
            for k in 0..g {
                main += &format!("test \"batch{k}\" {{\n");
                for case in k * width..(k + 1) * width {
                    let input = case as u64 + 1;
                    let mut value = input;
                    for j in 0..self.functions {
                        let multiplier = 2 + (self.seed % 17 + (case % 4) as u64 + j as u64) % 13;
                        let bias = if j == 0 && input % 2 == 1 { 2 } else { 1 };
                        value = (value * multiplier + bias) % 65521;
                    }
                    let module = path(case % self.modules);
                    main += &format!(
                        "    assert {module}score({module}Input {{ value: {input} }}) == {value}u64\n"
                    );
                }
                main += "}\n";
                tests += 1;
            }
        }
        files.insert(format!("main.{ext}"), main);
        let lines: usize = files
            .iter()
            .filter(|(p, _)| p.starts_with('m'))
            .map(|(_, s)| s.lines().count())
            .sum();
        let mut metrics = json!({"generator":1,"backend":lang,"backend_version":1,"units":1,"modules":self.modules,"source_lines":lines,"types":self.modules+usize::from(enum_docs),"functions":self.modules*(self.functions+2)+1+usize::from(repair)+usize::from(matches!(edit,"generic-control"|"E18")),"tests":tests,"expected":expected,"edges":self.graph["edges"],"depth":self.graph["depth"]});
        if let Some(g) = groups {
            metrics["test_groups"] = json!(g);
            metrics["score_assertions"] = json!(96);
            metrics["backend_version"] = json!(2);
        }
        if let Some(n) = enum_users {
            metrics["backend_version"] = json!(3);
            metrics["types"] = json!(self.modules + 2);
            metrics["enum_users"] = json!(n);
            metrics["enum_user_modules"] = json!(
                (0..self.modules)
                    .filter(|i| i * 37 % 96 < usize::from(n))
                    .collect::<Vec<_>>()
            );
        }
        Ok((files, metrics))
    }
}
pub fn hashes(files: &Files) -> Files {
    files.iter().map(|(k, v)| (k.clone(), hash(v))).collect()
}
pub fn apply(dir: &Path, before: &Files, after: &Files) -> Result<V> {
    fs::create_dir_all(dir)?;
    let mut changes = json!({});
    for name in before.keys().chain(after.keys()).collect::<BTreeSet<_>>() {
        if before.get(name) == after.get(name) {
            continue;
        }
        let p = dir.join(name);
        ensure!(!p.is_symlink(), "unexpected symlink");
        if let Some(text) = after.get(name) {
            fs::write(p, text)?
        } else {
            fs::remove_file(p)?
        }
        changes[name] =
            json!({"before":before.get(name).map(hash),"after":after.get(name).map(hash)});
    }
    Ok(changes)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn graph_contract() {
        for t in strings(&registry().unwrap()["topologies"]) {
            let m = Model::new(t, 40, 4, 42).unwrap();
            assert_eq!(m.edges.len(), 40);
            for (i, v) in m.edges.iter().enumerate() {
                assert!(v.len() <= 8 && v.iter().all(|j| *j < i))
            }
            assert_eq!(m.edges, edges(t, 40, 42).unwrap());
            assert_eq!(
                m.dependents.iter().sum::<usize>(),
                m.graph["dependencies"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_u64().unwrap() as usize)
                    .sum::<usize>()
            );
        }
        assert_ne!(
            edges("vascular", 20, 1).unwrap(),
            edges("vascular", 20, 2).unwrap()
        );
        assert!(Model::new("heart", 1, 2, 42).is_err());
        assert!(Model::new("cycle", 5, 2, 42).is_err());
    }
    #[test]
    fn fanout_changes_only_the_referenced_enum() {
        let m = Model::new("heart", 96, 4, 42).unwrap();
        let mut normalized = None;
        for n in [1, 16, 48, 96] {
            let render = |edit| {
                m.render_grouped("blood", edit, 0, 0, Some(96), Some(n))
                    .unwrap()
            };
            let (mut files, metrics) = render("ordered");
            assert_eq!(metrics["tests"], 97);
            assert_eq!(metrics["types"], 98);
            let (reversed, after) = render("reverse");
            assert_eq!(metrics, after);
            let mut expected = files.clone();
            let hub = expected.get_mut("m0.blood").unwrap();
            *hub = hub.replace(
                "enum Adjustment { Fixed, Double }",
                "enum Adjustment { Double, Fixed }",
            );
            assert_eq!(expected, reversed);
            let mut users = 0;
            for i in 0..96 {
                let src = files.get_mut(&format!("m{i}.blood")).unwrap();
                let uses = src.matches("probe.m0.Adjustment.").count();
                users += usize::from(uses == 2);
                assert_eq!(uses + src.matches("probe.m0.Allocation.").count(), 2);
                *src = src.replace("probe.m0.Allocation.", "probe.m0.Adjustment.");
            }
            assert_eq!(users, usize::from(n));
            assert_eq!(&files, normalized.get_or_insert_with(|| files.clone()));
        }
    }

    #[test]
    fn grouping_preserves_inputs_and_expected_scores() {
        let mut reference = None;
        for n in [4, 96] {
            let model = Model::new("heart", n, 4, 42).unwrap();
            let mut same_source = None;
            for groups in [4, 96] {
                let (mut files, info) = model
                    .render_grouped("blood", "ordered", 0, 0, Some(groups), None)
                    .unwrap();
                assert_eq!(info["tests"], groups + 1);
                let (reversed, _) = model
                    .render_grouped("blood", "reverse", 0, 0, Some(groups), None)
                    .unwrap();
                let mut expected = files.clone();
                let hub = expected.get_mut("m0.blood").unwrap();
                *hub = hub.replace("Fixed, Double", "Double, Fixed");
                assert_eq!(expected, reversed);
                let main = files.remove("main.blood").unwrap();
                let cases: Vec<_> = main
                    .lines()
                    .filter_map(|line| {
                        line.split_once("value: ")
                            .map(|(_, answer)| answer.to_string())
                    })
                    .collect();
                assert_eq!(cases.len(), 96);
                assert_eq!(main.matches("test \"batch").count(), groups);
                assert_eq!(&cases, reference.get_or_insert_with(|| cases.clone()));
                let assertions = main
                    .lines()
                    .filter(|l| l.starts_with("    assert "))
                    .collect::<Vec<_>>()
                    .join("\n");
                files.insert("main.blood".into(), assertions);
                assert_eq!(&files, same_source.get_or_insert_with(|| files.clone()));
            }
        }
    }
    #[test]
    fn repair_revisions_keep_the_arithmetic_and_test_constant() {
        let model = Model::new("heart", 4, 2, 42).unwrap();
        let render = |edit| model.render("blood", edit, 0, 0).unwrap();
        let (base, initial) = render("ordered");
        assert_eq!(initial["tests"], 5);
        for (edit, cmp) in [
            ("reverse", "Less"),
            ("wrong-fix", "Equal"),
            ("fixed", "Greater"),
        ] {
            let (files, info) = render(edit);
            assert_eq!(info, initial);
            let mut expected = base.clone();
            let hub = expected.get_mut("m0.blood").unwrap();
            *hub = hub
                .replace("Fixed, Double", "Double, Fixed")
                .replace("is .Less", &format!("is .{cmp}"));
            assert_eq!(files, expected);
        }
        assert!(model.render("rust", "ordered", 0, 0).is_err());
    }

    #[test]
    fn enum_revision_changes_only_the_hub_docs() {
        let m = Model::new("heart", 4, 2, 42).unwrap();
        let (base, metrics) = m.render("blood", "E26", 0, 0).unwrap();
        assert_eq!(metrics["expected"], 41146);
        assert_eq!(metrics["types"], 5);
        for i in 0..4 {
            assert!(base[&format!("m{i}.blood")].contains("probe.m0.Adjustment.Fixed"));
        }
        for step in 1..=6 {
            let (next, info) = m.render("blood", "E26", 0, step).unwrap();
            assert_eq!(info, metrics);
            let mut restored = next;
            let hub = restored.get_mut("m0.blood").unwrap();
            assert!(hub.contains(&format!("/// Adjustment revision {step:04}")));
            *hub = hub.replace(&format!("revision {step:04}"), "revision 0000");
            assert_eq!(restored, base);
        }
        assert!(m.render("rust", "E26", 0, 1).is_err());
    }

    #[test]
    fn existing_comment_changes_one_byte() {
        let m = Model::new("heart", 4, 2, 42).unwrap();
        for lang in ["rust", "blood"] {
            for edit in REVISIONS {
                let (a, x) = m.render(lang, edit, 0, 0).unwrap();
                let (b, y) = m.render(lang, edit, 0, 1).unwrap();
                let marker = if matches!(edit, "E23" | "E25") {
                    "///"
                } else {
                    "// "
                };
                let scope = match (edit, lang) {
                    ("E24" | "E25", _) => "pub ",
                    (_, "blood") => "priv ",
                    _ => "",
                };
                let needle = format!("{marker} Adjustment A\n{scope}const BIAS");
                assert_eq!(
                    a.values()
                        .map(|v| v.matches(&needle).count())
                        .sum::<usize>(),
                    1
                );
                for (path, text) in a {
                    assert_eq!(b[&path], text.replace("Adjustment A", "Adjustment B"));
                }
                assert_eq!(x["expected"], y["expected"]);
            }
        }
    }

    #[test]
    fn revisions() {
        let m = Model::new("heart", 4, 2, 42).unwrap();
        assert_eq!(m.target("hub").unwrap(), 0);
        assert_eq!(m.dependents, [3, 0, 0, 0]);
        for lang in ["rust", "blood"] {
            let (base, info) = m.render(lang, "E00", 0, 0).unwrap();
            assert_eq!(info["expected"], 41120);
            let (plain, a) = m.render(lang, "E21", 0, 1).unwrap();
            let (doc, b) = m.render(lang, "E04", 0, 1).unwrap();
            assert_eq!(a["expected"], info["expected"]);
            assert_eq!(b["expected"], info["expected"]);
            let mut diff = vec![];
            assert!(plain.keys().eq(doc.keys()));
            for (path, source) in &plain {
                let other = &doc[path];
                assert_eq!(source.len(), other.len());
                diff.extend(source.bytes().zip(other.bytes()).filter(|(x, y)| x != y));
            }
            assert_eq!(diff, [(b' ', b'/')]);
            let tmp = tempfile::tempdir().unwrap();
            apply(tmp.path(), &Files::new(), &base).unwrap();
            for id in 0..=17 {
                let edit = format!("E{id:02}");
                let (new, v) = m.render(lang, &edit, 0, 1).unwrap();
                assert_eq!(new, m.render(lang, &edit, 0, 1).unwrap().0);
                assert_eq!(base == new, matches!(id, 0 | 1 | 16));
                assert_eq!(
                    v["expected"],
                    m.render(if lang == "rust" { "blood" } else { "rust" }, &edit, 0, 1)
                        .unwrap()
                        .1["expected"]
                );
                apply(tmp.path(), &base, &new).unwrap();
                apply(tmp.path(), &new, &base).unwrap();
                assert_eq!(lab::manifest(tmp.path()).unwrap(), json!(hashes(&base)));
            }
        }
    }
}
