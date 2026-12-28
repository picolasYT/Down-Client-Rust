import hashlib, json, pathlib, tomllib, zipfile
ROOT=pathlib.Path(__file__).resolve().parents[1]
compat=json.loads((ROOT/"compatibility.json").read_text())
bundle=ROOT/"compat/mixins/mod_menu"
spec=tomllib.loads((bundle/"horizon-mixin.toml").read_text())
assert spec["compatibility"]["horizon_revision"]==compat["horizon_revision"]
mod=spec["mod"]
assert mod["id"]=="mod_menu"
for i in spec["injection"]:
    assert (bundle/i["helper"]).is_file()
files={"horizon-native.json":(json.dumps(dict(schema=1,id=mod["id"],version=mod["version"],game=compat["game"],horizon=compat["horizon_revision"],mixins=compat["horizon_mixins_revision"]),sort_keys=True,indent=2)+"\n").encode()}
for p in bundle.iterdir():
    if p.suffix in (".rs",".toml") or p.name=="LICENSE":
        files["mixins/mod_menu/"+p.name]=p.read_bytes()
out=ROOT/"target"/f"mod-menu-{mod['version']}-{compat['horizon_revision'][:7]}.hnmod"
out.parent.mkdir(exist_ok=True)
with zipfile.ZipFile(out,"w") as z:
    for name,data in sorted(files.items()):
        i=zipfile.ZipInfo(name,(2026,1,1,0,0,0))
        i.external_attr=0o100644<<16
        i.compress_type=zipfile.ZIP_DEFLATED
        z.writestr(i,data)
with zipfile.ZipFile(out) as z:
    assert z.testzip() is None and set(z.namelist())==set(files)
digest=hashlib.sha256(out.read_bytes()).hexdigest()
with (out.parent/"SHA256SUMS").open("a",encoding="utf-8") as sums:
    sums.write(f"{digest}  {out.name}\n")
print(out,digest)
