"""Build the offline Fleet architecture index from a source checkout. Python 3.11+."""
import argparse
import collections
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import tomllib

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CRATES = ROOT / "rust/crates"
DUTIES = "infra front seats fab gates bones hooks release tasks chat planner store console housekeeping actuators".split()
ALIASES = {"bones": "clock", "housekeeping": "cleanup"}
DOMAINS = {ALIASES.get(d, d) for d in DUTIES} | {"client", "staging", "rules", "culture"}


def check(ok, reason):
    if not ok:
        raise ValueError(reason)


def table(name, width):
    for i, line in enumerate((HERE / (name + ".tsv")).read_text().splitlines(), 1):
        cells = line.split("\t")
        check(len(cells) == width and all(cells), f"{name}:{i} expected {width} fields")
        yield cells


def build(tmp):
    out = collections.defaultdict(list)
    tracked = subprocess.check_output(["git", "ls-files", "-z"], cwd=ROOT).decode().split("\0")[:-1]
    patches = sorted(p for p in tracked if p.startswith("go/kept-client/") and p.endswith(".patch"))
    assembled = tmp / "assembled"
    for rel in tracked:
        if rel.startswith("go/client/"):
            dest = assembled / rel.removeprefix("go/client/")
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / rel, dest)
    for patch in patches:
        subprocess.run(["git", "apply", "--ignore-space-change", str(ROOT / patch)], cwd=assembled, check=True)

    visited = {}
    excerpts = {}
    def sources(refs):
        links = []
        for ref in refs.split():
            rel, n = ref.rsplit(":", 1)
            first, _, rest = rel.partition("/")
            if first in DUTIES:
                rel = f"rust/crates/fleetd-{first}/src/{rest}"
            path = (tmp if first == "assembled" else ROOT) / rel
            if path not in visited:
                visited[path] = path.read_text().splitlines()
            line = int(n)
            check(0 < line <= len(visited[path]), ref)
            excerpts[f"{rel}:{n}"] = "\n".join(
                f"{i+1:5}  {visited[path][i][:400]}"
                for i in range(max(0, line-4), min(len(visited[path]), line+3))
            )
            links.append(f"{rel}:{n}")
        check(len(links) >= 2, refs)
        return links

    index = {}
    for name in ["client", "execution", "fabric", "people", "policy", "cross"]:
        for key, domain, q, refs, action, change, test in table(name, 7):
            check(key not in index and domain in DOMAINS, key)
            check(action in {"share", "repair", "retire", "investigate", "separate"}, key)
            index[key] = [key, domain, q, action, change, test, sources(refs)]
    observations = {}
    for key, kind, result, doc in table("observations", 4):
        check(key in index and key not in observations and (HERE.parent / doc).is_file(), key)
        observations[key] = [kind, result, doc]
    allocated = set()
    groups = set()
    for stage, name, ids, deps, goal in table("changes", 5):
        check(name not in groups and (deps == "none" or set(deps.split()) <= groups), name)
        groups.add(name)
        out["Plan"].append([stage, name, ids, deps, goal])
        for key in ids.split():
            check(key in index and key not in allocated, key)
            allocated.add(key)
            out["Decisions"].append(index[key] + [name, stage, observations.get(key)])
    check(allocated == index.keys(), index.keys() - allocated)
    for title, actors, flow, invariant, test, refs, related in table("journeys", 7):
        check(set(related.split()) <= groups, related)
        check(set(actors.split()) <= DOMAINS, actors)
        out["Journeys"].append([title, actors, flow, invariant, test, sources(refs), related])

    check(groups == {g for row in out["Journeys"] for g in row[6].split()}, "unlinked package")
    titles = {row[0] for row in out["Journeys"]}
    linked = set()
    for line in (HERE / "system.tsv").read_text().splitlines():
        title, *fields = line.split("\t")
        references = fields[5:]
        check(references and set(references) <= titles, title)
        linked.update(references)
        out["System"].append([title, fields[:4], fields[4], references])
    check(linked == titles, titles - linked)

    def rows(name):
        return [json.loads(s) for s in (ROOT / f"ledger/{name}.jsonl").read_text().splitlines() if s.strip()]

    def rust(name):
        crate, file = name.split("/", 1)
        return (CRATES / ("fleetd-" + crate) / "src" / file).read_text()

    for crate in sorted(CRATES.glob("fleetd-*")):
        cargo = tomllib.loads((crate / "Cargo.toml").read_text())
        for dep in sorted(cargo.get("dependencies", {})):
            if dep.startswith("fleetd-"):
                out["Cargo"].append([crate.name[7:], dep[7:], str(crate.relative_to(ROOT) / "Cargo.toml")])
    current = re.findall(r"\((\d+), fleetd_(\w+)::DUTY\)", rust("front/lib.rs"))
    check([(int(i), d) for i, d in current] == list(enumerate(DUTIES))[2:], "front duty table changed")
    for r in rows("routes-duty1"):
        out["Socket"].append([r["op"], DUTIES[r["duty"]], r["serve"],
                              "conditional" if r.get("writes_by_request") else "write" if r.get("mutating") else "read",
                              " ".join(r["fields"])])
    for r in rows("duty5"):
        if r["class"] == "timer":
            out["Timers"].append([r["id"], r["status"], str(r.get("producer_duty", "")), r.get("kind"), r.get("divergence", "")])
    server = rust("fab/server.rs")
    direct = server.split("let result = match op {", 1)[1].split("unknown rpc op", 1)[0]
    bridge = server.split("pub const LAND_BRIDGE_OPS:", 1)[1].split("];", 1)[0]
    for arm in re.findall(r'^            (".*?") =>', direct, re.M):
        for op in re.findall(r'"([^"]+)"', arm):
            out["Fab RPC"].append([op, "server match"])
    out["Fab RPC"].extend([op, "land bridge"] for op in re.findall(r'"([^"]+)"', bridge))
    for file in ["fab/gen3_schema16.sql", "fab/sqlite_store.rs"]:
        for relation in re.findall(r"CREATE TABLE (?:IF NOT EXISTS )?(\w+)", rust(file).split("#[cfg(test)]\nmod tests")[0]):
            if [relation, file] not in out["Fab tables"]:
                out["Fab tables"].append([relation, file])
    pages = rust("console/registry.rs").split("pub const PAGES:", 1)[1].split("\n];", 1)[0]
    for line in pages.splitlines():
        if "page!(" in line:
            fields = re.findall(r'"([^"]*)"', line)
            check(len(fields) >= 6, line)
            out["Pages"].append(fields[:6])
    check(len(out["Pages"]) == pages.count("page!("), "unparsed page")
    for estate in ["fleet", "fab"]:
        catalog = json.loads(rust(f"store/settings/shipped_{estate}.json"))
        for name, entry in catalog["keys"].items():
            out["Settings"].append([estate, name, entry.get("type", ""), entry.get("doc", "")])
    for file in (ROOT / "rules/files.txt").read_text().splitlines():
        check((ROOT / "rules" / file).is_file(), file)
        out["Rule files"].append([file, "rules/files.txt"])

    # Mirror front/words.rs. Keep both namespaces before the Fleet-first collapse.
    owners = {"fleet": {}, "fab": {}}
    words = rust("front/words.rs")
    maps = re.findall(r"ledger/(duty\d+)\.jsonl", words.split("const MAPS:", 1)[1].split("];", 1)[0])
    check(maps, "no duty maps")
    for src in ["rows"] + maps:
        for r in rows(src):
            match = re.fullmatch(r"invocation:(routes|aliases|q):(fleet|fab) (.+)", r["id"])
            if match:
                section, ns, verb = match.groups()
                if ns == "fab" and section == "q":
                    continue
                duty = int(r["gen5_duty"].split("-")[0]) if src == "rows" else r["duty"]
                owners[ns][verb] = [DUTIES[duty], src]
    fleet, fab = owners.values()
    for verb in sorted(fleet.keys() | fab.keys()):
        a, b = fleet.get(verb, ["", ""]), fab.get(verb, ["", ""])
        out["Verbs"].append([verb, a[0], b[0], a[0] or b[0], a[1], b[1]])
    for filename in ["routes", "routes-client"]:
        catalog = json.loads((ROOT / f"go/kept-client/{filename}.json").read_text())
        for section in ["routes", "aliases", "retired", "not_yet", "wraps", "scripts"]:
            for cmd, value in catalog.get(section, {}).items():
                out["Go routes"].append([cmd, filename, section, json.dumps(value, ensure_ascii=False)])
    for rel in tracked:
        if rel.startswith("docs/architecture/"):
            continue
        parts = rel.split("/")
        bucket = parts[2][7:] if rel.startswith("rust/crates/fleetd-") else parts[0] if len(parts)>1 else "root"
        data = (ROOT / rel).read_bytes()
        out["Files"].append([rel, bucket, len(data), "binary" if b"\0" in data else data.count(b"\n")])
    for path in sorted(assembled.rglob("*")):
        if path.is_file():
            out["Files"].append([str(path.relative_to(tmp)), "assembled", path.stat().st_size, path.read_bytes().count(b"\n")])
    return out, excerpts


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, help="write a self-contained HTML map")
    parser.add_argument("--json", type=Path, help="write index data for comparisons")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        data, excerpts = build(Path(tmp))
    print({name: len(records) for name, records in data.items()})
    body = json.dumps(data, ensure_ascii=False)
    if args.json:
        args.json.write_text(body + "\n")
    if args.output:
        template = (HERE / "map.html.in").read_text()
        template = template.replace("/*EXCERPTS*/", json.dumps(excerpts).replace("<", "\\u003c"))
        args.output.write_text(template.replace("/*DATA*/", body.replace("<", "\\u003c")))
