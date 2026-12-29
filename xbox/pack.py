"""Puts the app and the game into one install file (.msix), signed. Run: python3 pack.py"""
import base64, hashlib, os, re, shutil, subprocess, zipfile
from xml.sax.saxutils import quoteattr as q
H = os.path.dirname(os.path.abspath(__file__)); P = f"{H}/pkg"; G = os.environ.get("GAME", f"{H}/../out"); V = os.environ.get("VERSION", "1.0.0.0")
shutil.rmtree(P, ignore_errors=True); os.makedirs(f"{P}/Assets"); shutil.copytree(G, f"{P}/game")
for x in ("sw.js", "offline-manifest.json", "source.tar.gz"):
    if os.path.exists(f"{P}/game/{x}"): os.remove(f"{P}/game/{x}")
shutil.copy(f"{H}/web/xbox.js", f"{P}/game/xbox.js")
for r, _, fs in os.walk(f"{P}/game"):
    for f in fs:
        if f.endswith(".html"):
            t = open(f"{r}/{f}", encoding="utf8").read(); assert t.count("<head>") == 1
            open(f"{r}/{f}", "w", encoding="utf8").write(t.replace("<head>", '<head><script src="/xbox.js"></script>'))
shutil.copy(f"{H}/app/target/x86_64-pc-windows-msvc/release/suvat.exe", P)
shutil.copy(f"{H}/dl/wv2/runtimes/win-x64/native_uap/Microsoft.Web.WebView2.Core.dll", P)
shutil.copy(f"{H}/dl/wv2/LICENSE.txt", f"{P}/WebView2-LICENSE.txt")
for f in ("LICENSE", "CREDITS.md", "THIRD_PARTY_NOTICES.md"): shutil.copy(f"{H}/../{f}", f"{P}/{f}.txt" if "." not in f else P)
subprocess.run(["node", f"{H}/icons.cjs", f"{P}/Assets"], check=True)
classes = "".join(f'<ActivatableClass ActivatableClassId="Microsoft.Web.WebView2.Core.{c}" ThreadingModel="both"/>' for c in ("CoreWebView2Environment", "CoreWebView2EnvironmentOptions", "CoreWebView2ControllerWindowReference", "CoreWebView2CustomSchemeRegistration"))
open(f"{P}/AppxManifest.xml", "w", encoding="utf8").write(f'''<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10" xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10" xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities" IgnorableNamespaces="uap rescap">
  <Identity Name="ZakEdwards.SUVAT" Publisher="CN=Zak Edwards" Version="{V}" ProcessorArchitecture="x64"/>
  <Properties><DisplayName>SUVAT</DisplayName><PublisherDisplayName>Zak Edwards</PublisherDisplayName><Logo>Assets\\Store.png</Logo></Properties>
  <Dependencies><TargetDeviceFamily Name="Windows.Universal" MinVersion="10.0.17763.0" MaxVersionTested="10.0.26100.0"/></Dependencies>
  <Resources><Resource Language="en-gb"/></Resources>
  <Applications>
    <Application Id="App" Executable="suvat.exe" EntryPoint="Suvat.App">
      <uap:VisualElements DisplayName="SUVAT" Description="A-Level mechanics from the driver's seat. Based on LibreCorsa." BackgroundColor="#08090D" Square150x150Logo="Assets\\Square150.png" Square44x44Logo="Assets\\Square44.png">
        <uap:DefaultTile Wide310x150Logo="Assets\\Wide.png" Square310x310Logo="Assets\\Square310.png"/>
        <uap:SplashScreen Image="Assets\\Splash.png" BackgroundColor="#08090D"/>
      </uap:VisualElements>
    </Application>
  </Applications>
  <Capabilities><Capability Name="internetClient"/><rescap:Capability Name="expandedResources"/></Capabilities>
  <Extensions><Extension Category="windows.activatableClass.inProcessServer"><InProcessServer><Path>Microsoft.Web.WebView2.Core.dll</Path>{classes}</InProcessServer></Extension></Extensions>
</Package>
''')
TYPES = {"html": "text/html", "js": "text/javascript", "css": "text/css", "json": "application/json", "png": "image/png", "xml": "application/vnd.ms-appx.manifest+xml", "exe": "application/x-msdownload", "dll": "application/x-msdownload", "txt": "text/plain"}
names = sorted(os.path.relpath(f"{r}/{f}", P) for r, _, fs in os.walk(P) for f in fs)
names.remove("AppxManifest.xml"); names.append("AppxManifest.xml")
for n in names: assert re.fullmatch(r"[A-Za-z0-9 ._~/@+()-]+", n), n
enc = lambda n: n.replace(" ", "%20")
exts, over, blocks = set(), "", ""
OUT = f"{H}/SUVAT-unsigned.msix"
if os.path.exists(OUT): os.remove(OUT)
with zipfile.ZipFile(OUT, "w", zipfile.ZIP_STORED) as z:
    def add(n, data, how=zipfile.ZIP_STORED): i = zipfile.ZipInfo(n, (2026, 12, 29, 12, 0, 0)); i.create_system = 0; i.compress_type = how; z.writestr(i, data)
    for n in names:
        d = open(f"{P}/{n}", "rb").read(); add(enc(n), d)
        b = "".join(f'<Block Hash="{base64.b64encode(hashlib.sha256(d[k:k+65536]).digest()).decode()}"/>' for k in range(0, len(d), 65536))
        blocks += f'<File Name={q(n.replace("/", chr(92)))} Size="{len(d)}" LfhSize="{30 + len(enc(n))}">{b}</File>'
        e = os.path.splitext(n)[1][1:].lower()
        if e: exts.add(e)
        else: over += f'<Override PartName={q("/" + enc(n))} ContentType="application/octet-stream"/>'
    add("AppxBlockMap.xml", ('<?xml version="1.0" encoding="UTF-8" standalone="no"?>\r\n<BlockMap xmlns="http://schemas.microsoft.com/appx/2010/blockmap" HashMethod="http://www.w3.org/2001/04/xmlenc#sha256">' + blocks + "</BlockMap>").encode())
    d = "".join(f'<Default Extension="{e}" ContentType="{TYPES.get(e, "application/octet-stream")}"/>' for e in sorted(exts))
    add("[Content_Types].xml", ('<?xml version="1.0" encoding="UTF-8"?>\r\n<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">' + d + over + '<Override PartName="/AppxBlockMap.xml" ContentType="application/vnd.ms-appx.blockmap+xml"/></Types>').encode(), zipfile.ZIP_DEFLATED)  # the signing tool rewrites this one compressed
K = f"{H}/key"; os.makedirs(K, exist_ok=True)
if not os.path.exists(f"{K}/k.pem"):
    subprocess.run(["openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-sha256", "-days", "3650", "-subj", "/CN=Zak Edwards", "-addext", "extendedKeyUsage=codeSigning", "-addext", "keyUsage=critical,digitalSignature", "-addext", "basicConstraints=critical,CA:FALSE", "-keyout", f"{K}/k.pem", "-out", f"{K}/c.pem"], check=True, stderr=subprocess.DEVNULL)
S = f"{H}/SUVAT.msix"
if os.path.exists(S): os.remove(S)
subprocess.run(["osslsigncode", "sign", "-h", "sha256", "-certs", f"{K}/c.pem", "-key", f"{K}/k.pem", "-in", OUT, "-out", S], check=True)
print(len(names), "files,", os.path.getsize(S) // 1048576, "MB")
