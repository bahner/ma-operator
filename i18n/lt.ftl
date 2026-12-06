# operator — Lietuvių
lang-name = Lietuvių
label-nick = slapyvardis
new-identity-nick-help = Pasirinkite slapyvardį 間-space. Tai tik slapyvardis, jį galėsite bet kada pakeisti.
error-nick-required = slapyvardis privalomas
error-nick-invalid = slapyvardyje negali būti tarpų ar @

# ── Prisijungimo puslapis ─────────────────────────────────────────────────
tab-login = prisijungti
tab-new-identity = nauja tapatybė
tab-import-profile = importuoti profilį
tab-config = nustatymai
ipfs-config-help = Pasirinkite, kaip operator skaito IPFS turinį. Viešasis režimas tikrina turinį; tarpinės URL netikrina ir gali būti vietinė arba nuotolinė.
ipfs-mode-public = viešoji
ipfs-mode-local = tarpinės URL
label-passphrase = slaptažodžio frazė
label-username = vartotojo vardas
label-confirm-passphrase = patvirtinti slaptažodžio frazę
label-did = DID
label-profile-cid = profilio CID
label-or-file = arba failas
btn-login = prisijungti
btn-export = eksportuoti
btn-generate = generuoti
btn-new-endpoint = naujas galas
btn-import-profile = importuoti profilį
btn-show-qr = rodyti QR
btn-scan-qr = skenuoti QR
qr-scan-hint = Nukreipkite kamerą į operator profilio QR kodą.
qr-error-camera = kamera nepasiekiama: { $e }
qr-error-too-large = profilis per didelis QR kodui
passphrase-warning = Prarasta slaptažodžio frazė = prarasta tapatybė. Atkūrimas neįmanomas.
import-profile-help = Importuokite profilį naudodami CID arba failą. Reikalinga ta pati prieigos frazė, naudota skelbiant.
import-profile-detected-user = Profilis priklauso: { $name }
status-unlocking = atrakinamas...
status-generating = generuojama tapatybė...
status-reading-file = skaitomas failas...
status-fetching-profile = profilis gaunamas iš IPFS...
login-restored-from-cache = IPFS profile unavailable ({ $e }) — restored from local cache
status-imported = importuota '{ $name }' — perjunkite į Prisijungimo skirtuką
status-importing-profile = importuojamas profilis...
profile-import-done = profilis importuotas '{ $name }' — { $n } raktų įkelta
error-wrong-passphrase = neteisinga slaptažodžio frazė: { $e }
error-identity-not-found = tapatybė '{ $name }' nerasta
error-username-required = vartotojo vardas yra privalomas
error-passphrase-required = slaptažodžio frazė yra privaloma
error-passphrases-no-match = slaptažodžio frazės nesutampa
error-profile-source-required = pateikite CID arba įkelkite failą
error-did-required = įveskite savo DID
error-profile-fetch = nepavyko gauti profilio: { $e }
error-profile-no-username = profilis neturi vartotojo vardo
error-profile-no-identity = tapatybė '{ $name }' nerasta — pirmiausia importuokite tapatybę

# ── Terminalo sistemos pranešimai ─────────────────────────────────────────
msg-logged-in = operator v{ $version } — prisijungta kaip { $username }
msg-type-help = Įveskite .help, kad gautumėte komandų sąrašą.
msg-getting-started = Pabandykite: say Hello world, look, .help arba help.
msg-connecting = jungiamasi prie iroh...
msg-iroh-ready = iroh galinys paruoštas
msg-iroh-failed = iroh: { $e }
msg-auto-published = DID paskelbtas per vietinį 間 ({ $url })
msg-identity-publication-propagating = Tapatybės publikavimas dar sklinda; entry atidėtas: { $e }
msg-trusted-ma-searching = Ieškoma patikimo MA ({ $did })
msg-trusted-ma-lookup-wait = Patikimo MA paieška gali užtrukti iki { $seconds } sekundžių.
msg-trusted-ma-not-discovered = Patikimo MA nerasta. Paieška galėjo laikinai nepavykti. Bandykite `.ma` dar kartą.
msg-identity-first-publish = Tapatybė publikuojama. Tai gali užtrukti iki { $seconds } sekundžių.
msg-ma-connecting-matrix = bandoma prijungti jus prie 間trix
msg-ma-checking-url = 間: { $url }
msg-local-ma-unreachable = 間: { $url } × { $seconds }s
msg-runtime-pinging = ping: { $did }
msg-runtime-ping-timeout = ping: { $did } × { $seconds }s
msg-startup-enter-skipped = ↛ { $target }
msg-local-ma-claimed = vietinis 間 pareikštas
msg-local-ma-already-claimed = vietinis 間 jau pareikštas
msg-local-ma-claim-failed = nepavyko pareikšti vietinio 間
msg-identity-not-published = Tapatybė nerasta internete — jei 間 įdiegtas vietoje, paleisk '.ma: claim [port]' ir tada '.my.identity!publish @ma'. Parašyk '.help/publish' dėl detalių.
msg-blocked = ⊗ užblokuota [{ $cap }]: { $from }
msg-focus-cleared = fokusas išvalytas
msg-left = left
msg-focusing = fokusuojama { $did } kaip { $prompt }
msg-set = { $path }: { $value }
msg-deleted = ištrinta { $path } ({ $count } įrašai)
msg-read-only = { $path } yra tik skaitomas
msg-subtree-set = { $path } yra pomedis; nustatymas atsisakytas
msg-ancestor-leaf = { $path } protėvis yra lapas; šešėliavimas atsisakytas
msg-key-not-found = raktas nerastas: { $path }
msg-link-not-connected = nuorodos gavimo klaida: neprisijungta
msg-link-fetch-error = nuorodos gavimo klaida: { $e }
msg-link-key-not-found = raktas `{ $key }` nerastas susietame dokumente

# ── Pseudonimų tikrinimas ─────────────────────────────────────────────────
err-alias-name-empty = pseudonimo pavadinimas negali būti tuščias
err-alias-has-dot = pseudonimo pavadinimas negali turėti '.'
err-alias-has-fragment = pseudonimo pavadinimas negali turėti '#'
err-alias-value-fragment = pseudonimo reikšmė gali turėti daugiausia vieną netuščią DID-URL fragmentą
err-alias-value-path = pseudonimo reikšmė turi būti did:ma:<ipns> DID arba DID-URL (be kelio)
err-alias-not-did = pseudonimo reikšmė turi prasidėti did:ma:
err-unknown-alias = nežinomas pseudonimas: @{ $name }
err-bare-did = tikėtasi gryno did:ma:<ipns> (be fragmento ar kelio), gauta { $did }

# ── Redaktorius ───────────────────────────────────────────────────────────
btn-save = Išsaugoti
btn-eval = Vykdyti
btn-cancel = Atšaukti
msg-jobs-cancelled = darbai atšaukti
btn-close = Uždaryti
btn-reply = Atsakyti
btn-publish = Publikuoti
btn-publish-ipld = Publikuoti IPLD
msg-reply-sent = atsakymas išsiųstas
msg-reply-failed = atsakymo siuntimas nepavyko: { $e }
msg-entity-publish-sent = esybė { $name }: publikavimas išsiųstas
msg-entity-publish-failed = esybės publikavimas nepavyko: { $e }
msg-kind-publish-failed = tipo publikavimas nepavyko: { $e }
msg-field-publish-sent = esybė { $name }.{ $field }: publikavimas išsiųstas
msg-field-publish-failed = lauko publikavimas nepavyko: { $e }
msg-acl-publish-sent = vykdymo laiko ACL: publikavimas išsiųstas
msg-crud-edit-publish-sent = { $path }: publikavimas išsiųstas
msg-acl-publish-failed = vykdymo laiko ACL publikavimas nepavyko: { $e }
msg-yaml-error = YAML klaida: { $e }
msg-editor-saved = { $path }:išsaugoti
msg-fetch-review = gauta { $cid } — peržiūrėkite prieš vykdymą
msg-fetch-failed = gavimas { $cid }: { $e }

# ── Veiksmažodžiai — pašto dėžutė ────────────────────────────────────────
inbox-empty = pašto dėžutė tuščia
inbox-entry-not-found = pašto dėžutės įrašas { $n } nerastas
inbox-no-message-id = pašto dėžutės įrašas { $n } neturi message_id
inbox-no-verb = pašto dėžutės įrašui { $n } nėra veiksmažodžio `{ $verb }`
inbox-filter-no-arg = filtras reikalauja DID arba slapyvardžio argumento
inbox-filter-empty = nėra žinučių iš { $did }

# ── Veiksmažodžiai — vykdymo laikas ──────────────────────────────────────
discover-fetch-failed = aptikimas nepavyko { $url }: { $e }
discover-json-error = aptikimas nepavyko: neteisingas JSON iš { $url }: { $e }
discover-missing-did = aptikimas nepavyko: status.json trūksta privalomo lauko `did`
discover-invalid-did = aptikimas nepavyko: tikėtasi, kad `did` prasideda did:ma:, gauta `{ $did }`
discover-no-endpoint = aptikimo įspėjimas: `endpoint_id` trūksta status.json; išsaugota tik DID
discover-hint-endpoint-not-found = Užuomina: endpoint not found. Check that 間 exposes /status.json on port 5003.
discover-hint-server-error = Užuomina: runtime returned a server error. Check 間 logs and retry.
discover-hint-network = Užuomina: network/connectivity issue. Start 間, verify localhost:5003 is reachable, and allow local HTTP access in the browser.
discover-hint-generic = Užuomina: verify 間 and IPFS Desktop are running, then retry `.ma`.
discover-success = 間 aptikta { $url }
discover-did-line = DID: { $did }
discover-alias-hint =   slapyvardis @ma sukurtas — paleisk '.my.identity!publish @ma' savo tapatybei paskelbti.
claim-success = Vykdymo laikas pareikštas { $did }
claim-conflict = Vykdymo laikas jau pareikštas kitos tapatybės
claim-already-owned = Vykdymo laikas jau pareikštas šios tapatybės
claim-http-failed = pareikšimas nepavyko: HTTP { $status }
claim-error = pareikšimas nepavyko: { $e }
claim-no-session = neprisijungta; pirmiausia prisijunkite, kad pareikštumėte vykdymo laiką
runtime-no-verb = { $path } nėra veiksmažodžio `{ $verb }`

# ── Veiksmažodžiai — prieigos valdymas ───────────────────────────────────
acl-reset = .my.acl atstatytas (visiškai atviras)
err-persist = išsaugojimo klaida: { $e }
acl-no-verb = .my.acl nėra veiksmažodžio `{ $verb }`

# ── Veiksmažodžiai — tapatybė ────────────────────────────────────────────
publish-usage = naudojimas: .my.identity!publish <did-arba-pseudonimas>
identity-exported = Paketas atsisiųstas kaip { $filename }
identity-export-failed = Eksportas nepavyko: { $e }

# ── Veiksmažodžiai — dokumentai ───────────────────────────────────────────
doc-content-empty = { $path } yra tuščias
doc-save-first = { $path } yra tuščias — pirmiausia išsaugokite
doc-missing-name = trūksta dokumento pavadinimo
doc-publish-usage = naudojimas: .my.doc.<pavadinimas>!publish <leidėjas>
doc-publish-ipld-usage = naudojimas: .my.doc.<pavadinimas>!publish-ipld <leidėjas>
doc-publish-failed = publikavimas { $path }: { $e }
doc-publish-ipld-failed = ipld publikavimas { $path }: { $e }
doc-publish-error-detail = publikavimas nepavyko [{ $code }]: { $err }
doc-publish-error-hint = Užuomina: { $hint }
doc-publish-hint-session = prisijunkite dar kartą, kad operator galėtų pasiekti jūsų tapatybės raktus
doc-publish-hint-target = use a valid publisher DID or alias that resolves to bare did:ma:<ipns>
doc-publish-hint-network = verify 間 runtime and IPFS are reachable, then retry
doc-publish-hint-resolve = patikrinkite, ar leidėjo DID dokumentas yra paskelbtas ir jame yra pasiekiamas galutinis taškas
doc-publish-hint-acl = ask the publisher operator to allow your DID in ACL
doc-publish-hint-runtime = vykdymo laikas / papildinys atmetė užklausą; patikrinkite priežastį ir ištaisę objektą / vykdymo laiką bandykite dar kartą
doc-publish-hint-ipfs = check local Kubo/IPFS health and publisher runtime status
doc-publish-hint-unknown = patikrinkite vykdymo laiko žurnalus, kad sužinotumėte išsamią priežastį, ir bandykite dar kartą
doc-store-sent = saugojimo užklausa išsiųsta ({ $id }) → { $publisher }; CID ateis per atsakymą
doc-ipld-store-sent = IPLD saugojimo užklausa išsiųsta ({ $id }) → { $publisher }; CID ateis per atsakymą
doc-fetch-done = gauta { $cid } → { $path } (nevykdyta)
doc-fetch-failed = gavimas { $cid }: { $e }
doc-fetch-usage = naudojimas: .my.doc.<pavadinimas>!fetch /ipfs/<cid>
doc-cid-value = { $path }.cid = { $cid }
doc-cid-not-set = { $path }.cid nenustatytas
doc-no-verb = { $path } nėra veiksmažodžio `{ $verb }`
path-no-verb = { $path } nėra veiksmažodžio `{ $verb }`

# ── Pagalbos tekstas — antraštės ──────────────────────────────────────────
help-header-operator = ── operator komandos ──────────────────────────────────────────────────────────
help-header-messaging = ── pranešimai ────────────────────────────────────────────────────────────
help-header-config = ── vietinė konfigūracijos gramatika ──────────────────────────────────────
help-header-common = ── dažni keliai ──────────────────────────────────────────────────────────
help-header-inbox = ── pašto dėžutė ──────────────────────────────────────────────────────────
help-header-documents = ── dokumentai ───────────────────────────────────────────────────────────
help-header-i18n = ── kalba ──────────────────────────── ─────────────────────────────
help-header-ma = ── 間-space ──────────────────────────────────────────────────────────────
help-header-ma-entry = ── įvedant 間 tarpą ────────────────────────── ──────────────────────────
help-footer = ─────────────────────────────────────────────────────────────────────────

help-cmd-help =   .help                        šis tekstas
help-cmd-clear =   .clear                       išvalyti terminalą
help-cmd-panic =   .panic                       paskutinė priemonė — naudokite, jei esate bėdoje
help-cmd-history =   .history [n]                 komandų istorija (nuoseklios dublikatai sujungti); pasirinktinis n rodo tik paskutines n eilutes
help-cmd-logout =   .logout                      atsijungti
help-cmd-batch =   .batch                       oceń dokument roboczy równolegle
help-cmd-batch-sync =   .batch!sync [timeout=60s] / .batch         oceń dokument roboczy linia po linii

help-msg-echo =   @alias                       rodyti išspręstą DID/DID-URL (žinutė nesiunčiama)
help-msg-send = @alias!msg body @alias:verb args siųsti pranešimą dalyviui
help-msg-fragment =   @alias#fragment:verb body  siųsti pseudonimui su aiškiu DID fragmentu
help-msg-escape =   \@name                       pažodinis @name (be pseudonimo paieškos)


help-config-get =   .path                        gauti lapo reikšmę arba išvardyti pomedį
help-config-filter =   .path [pavadinimas]          išvardyti vaikinių raktų pavadinimus su pavadinimu
help-config-full =   .path. [pavadinimas]         išvardyti visas pomedžio reikšmes su pavadinimu
help-config-set =   .path: value                 nustatyti lapą
help-config-delete =   .path:                       ištrinti lapą arba pomedį
help-config-verb =   .path!verb [args]            vykdyti vietinį veiksmažodį

help-my =   .my                          rodyti visą asmeninę konfigūraciją
help-aliases =   .my.aliases                  išvardyti pseudonimus
help-aliases-set =   .my.aliases.<name>: <did-url>    pridėti/atnaujinti pseudonimą (DID arba DID-URL)
help-aliases-del =   .my.aliases.<name>:          pašalinti pseudonimą
help-runtime-discover =   .ma: claim [port]          aptikti vietinį vykdymo laiką ir sukurti @ma pseudonimą
help-runtime-claim =   .ma: claim [port]             pareikšti vykdymo laiką savo DID
help-identity =   .my.identity                 rodyti tapatybės konfigūraciją
help-identity-did =   .my.identity.did             rodyti savo DID (tik skaitomas)
help-identity-publish =   .my.identity!publish @pub    publikuoti savo DID per leidėjo paslaugą
help-identity-export =   .my.identity!export          atsisiųsti savą tapatybės paketą
help-config-path =   .config                      rodyti visus .config.* įrašus

help-inbox =   .my.inbox                    išvardyti pašto dėžutę (pomedinė peržiūra)
help-inbox-n =   .my.inbox.N                  rodyti įrašo N laukus
help-inbox-from =   .my.inbox.N.from             siuntėjo DID įrašui N
help-inbox-reply =   .my.inbox.N!reply [body]     siųsti atsakymą (atidaro redaktorių be turinio)
help-inbox-open =   .my.inbox.N!open             atidaryti turinį tik skaitomame redaktoriuje
help-inbox-del =   .my.inbox.N:                 ištrinti įrašą N
help-inbox-delall =   .my.inbox:                   ištrinti visus pašto dėžutės įrašus
help-inbox-flush =   .my.inbox!flush              spausdinti visus įrašus terminale
help-inbox-filter =   .my.inbox!filter @who        rodyti tik @who įrašus
help-inbox-traverse =   .my.inbox.N.sender.<laukas>  naršyti siuntėjo DID dokumentą su vėlavimu

help-doc-edit =   .my.doc.<pavadinimas>!edit           atidaryti redaktorių su išsaugotu turiniu
help-doc-edit-cid =   .my.doc.<pavadinimas>!edit /ipfs/<cid>     gauti CID, atidaryti peržiūrai
help-doc-eval =   .my.doc.<pavadinimas>!eval           vykdyti išsaugotą turinį eilutė po eilutės
help-doc-publish =   .my.doc.<pavadinimas>!publish @pub   išsaugoti kaip neapdorotą blob (visi tipai)
help-doc-publish-ipld =   .my.doc.<pavadinimas>!publish-ipld @pub  išsaugoti YAML kaip struktūrizuotą DAG-CBOR IPLD mazgą
help-doc-fetch =   .my.doc.<pavadinimas>!fetch /ipfs/<cid>    importuoti CID turinį (be vykdymo)
help-doc-cid =   .my.doc.<pavadinimas>!cid            rodyti išsaugotą CID
help-doc-del =   .my.doc.<pavadinimas>:              ištrinti dokumentą

# ── Help text — language ──────────────────────────────────────────────────
help-i18n-intro = .my.i18n išsaugo kalbos nuostatas, susietas su jūsų tapatybe.
help-i18n-set = .my.i18n: <code>             choose the language operator uses for this identity
help-i18n-list = .my.i18n!list               galimų kalbų kodų sąrašas

# ── Help text — ma-space ──────────────────────────────────────────────────
help-ma-intro = 間 kambarys yra erdvė tarp 間 tapatybių. ma leidžia šioms tapatybėms rasti viena kitą ir bendrauti; kai tavo tapatybė paskelbta, gali dalyvauti.
help-ma-command =   .ma: claim [port] / .ma: did:ma:… / .ma                   prisijunk prie vietinio 間 runtime, perskaityk /status.json ir išsaugok .ma.ctx.*
help-ma-publish =   .my.identity!publish @ma     paskelbk savo DID dokumentą, kad kiti galėtų rasti tavo raktus ir endpoint
help-ma-security = Aiškiausia pasitikėjimo riba yra tavo paties 間 runtime su tavo paties IPFS Desktop/Kubo. Nuotolinis publisher gali būti naudingas, bet tada remiesi kito žmogaus paslauga.
help-ma-links = IPFS Desktop: https://docs.ipfs.tech/install/ipfs-desktop/  間 runtime: https://github.com/bahner/ma-runtime
help-ma-entry-topic =   .help/ma/entry             kaip įeiti į 間 kambarį

# ── Help text — ma-space entry ────────────────────────────────────────────
help-ma-entry-intro = Kai tavo tapatybė žinoma, .enter @ma leidžia įžengti į 間. Susirask pasaulį, įeik į jį ir dalyvauk iš ten.
help-ma-entry-steps = Paleisk IPFS Desktop ir ma, tada vykdyk .ma. Paskelbk su .my.identity!publish @ma, susirask pasaulį ir įeik su .enter @ma.
help-ma-entry-command =   .enter @ma                  įeiti į 間 per @ma runtime
help-ma-entry-toggle =   .enter                       įjunk arba išjunk kambario fokusą; tavo tapatybė lieka aktyvi
help-ma-entry-url =   ?enter=<runtime>             įeiti po prisijungimo iš bendrinamo URL

# ── Verbs — lang ─────────────────────────────────────────────────────────
lang-list-header = Galimos kalbos (nustatyti su .my.i18n: <code>):
err-lang-not-found = kalba nerasta: { $lang }

msg-send-failed = siuntimas nepavyko: { $e }
msg-not-logged-in = neprisijungęs

# ── CBOR / YAML codec errors ──────────────────────────────────────────────
yaml-parse-error = YAML analizės klaida: { $e }
yaml-not-mapping = YAML turi būti mapping (raktas: reikšmių poros); paprastas tekstas ir skaliarai negali būti saugomi kaip DAG-CBOR
dagcbor-encode-error = DAG-CBOR kodavimo klaida: { $e }
cbor-decode-error = CBOR dekodavimo klaida: { $e }
cbor-json-error = CBOR į JSON klaida: { $e }
yaml-serialise-error = YAML serializavimo klaida: { $e }
edit-reply-invalid = Netinkamas redagavimo atsakymas
doc-publish-ipld-error = IPLD paskelbimas nepavyko: { $e }

# ── Internal / session errors ─────────────────────────────────────────────
err-inbox-prune-persist = Gaunamų laiškų valymo išsaugojimo klaida: { $e }
err-config-load = Konfigūracijos įkėlimo klaida: { $e }
err-lang-persist = Kalbos išsaugojimo klaida: { $e }
err-history-parse = Istorijos analizės klaida: { $e }
err-history-load = Istorijos įkėlimo klaida: { $e }
err-history-count-invalid = istorijos skaičius turi būti teigiamas sveikasis skaičius
err-ipfs-reply-decode = IPFS atsakymo dekodavimo klaida: { $e }
err-edit-cbor = CBOR redagavimo klaida: { $e }
err-popup-blocked = Iššokantysis langas užblokuotas naršyklės
status-publishing = skelbiama

# ── redigering ─────────────────────────────────────────────────────
term-error = klaida
term-error-detail = klaida: { $detail }
msg-new-message = ← [{ $from }] naujas pranešimas — { $count } gautuosiuose
msg-chat = { $sender } sako { $body }

# ── Room events ───────────────────────────────────────────────────────────
room-say   = { $name } sako { $text }
room-emote = * { $name } { $text }
room-enter = * { $name } įeina į kambarį.
room-leave = * { $name } išeina iš kambario.
room-drop  = * { $name } numeta { $thing }.
room-take  = * { $name } paima { $thing }.
err-edit-decode-failed = redagavimas: dekodaravimo klaida: { $e }
err-edit-fetch-failed = redagavimas: gavimo klaida: { $e }

# ── Profile management ────────────────────────────────────────────────────
profile-delete-no-session = nėra aktyvios sesijos — profilio negalima ištrinti
profile-delete-error = profilio ištrynimas nepavyko: { $e }
profile-wrong-user = cannot set CID for another profile — only your own
profile-wrong-user-name = cannot set CID for '{ $name }' — only your own profile
profile-no-ma = no 間 runtime configured — run '.ma: claim [port]' first
profile-no-cid = no CID stored for this profile — run '!publish' first
profile-no-cid-in-doc = no profile CID found in DID document — run '!publish' first
profile-publish-sent = profilis užšifruotas ir išsiųstas į IPFS; DID dokumentas bus atnaujintas, kai ateis CID
profile-publish-done = profilis paskelbtas — DID dokumentas atnaujintas su ma.agent CID
profile-publish-failed = profile publish failed: { $e }
profile-fetch-done = profile fetched — { $n } keys loaded from IPFS
profile-fetch-failed = profile fetch failed: { $e }
msg-identity-exists = tapatybė jau paskelbta – profilis atnaujintas
profile-import-exists = profile '{ $name }' already exists — delete it first
profile-import-wrong-user = file contains profile '{ $found }', expected '{ $expected }'

# -- CID content operations
cid-op-binary = dvejetainis turinys (nerodomas)
cid-op-cat-truncated = ... (output truncated at { $n } lines)
cid-op-fetch-failed = failed to fetch content: { $e }
cid-op-unknown = unknown content operation: { $op }
cid-op-wc = { $lines } lines  { $words } words  { $chars } chars
profiles-empty = (nėra)
profiles-deleted = profilis { $name } ištrintas
profiles-not-found = profilis nerastas: { $name }

# -- Help topics index
help-header-topics = -- tematy -- wpisz .help/<topic>, aby zobaczyć szczegóły
help-topic-msg = .help/msg wiadomości
help-topic-ma = .help/ma                     間-erdvė, leidyba ir įėjimas
help-topic-path = .help/path                   lokali taškinio kelio gramatika
help-topic-my =   .help/my                     osobista config
help-topic-inbox =   .help/inbox                  skrzynka odbiorcza
help-topic-doc =   .help/doc                    dokumenty
help-topic-actor =   .help/actor                  zdalny actor
help-topic-zscheme =   .help/zscheme               įterptos Scheme išraiškos ir dokumentacija
help-topic-z =   .help/z                      viešas ir privatus Scheme turinys
help-unknown-topic =   .help/{ $topic }: nieznany temat

# -- Help actor section
help-header-actor = -- zdalni aktorzy
help-actor-echo =   @actor                       pokaż rozwiązany DID
help-actor-text = @actor[#entity]!msg|!say|!emote body         siųsti tiesioginį / pokalbio / emocijų pranešimą
help-actor-ping = @actor:ping                  gyvumo ping
help-actor-entities =   @actor/entities              wyświetl encje
help-actor-entities-get = @actor/entities/<n>          gauti objekto mazgą
help-actor-entities-set = @actor/entities/<n>: /ipfs/<cid>   set entity by IPFS reference
help-actor-entities-edit =   @actor/entities/<n>!edit     edytuj encję
help-actor-entities-del = @actor/entities/<n>:         ištrinti subjektą
help-actor-config-get =   @actor/config/<key>          pobierz wartość config
help-actor-config-set =   @actor/config/<key>: val     ustaw wartość config
help-actor-acl = @actor/acl                   get ACL
help-actor-acl-edit =   @actor/acl!edit              edytuj ACL
help-actor-fragment =   @actor#entity                wyślij do pluginu
help-actor-fragment-verb = @actor#entity:verb [args] do pluginu
help-header-cid-ops = ── Scheme actor calls ───────────────────────────────────────────────────
help-actor-cat = (@actor#entity:verb arg...) call an entity from Scheme and await its reply
help-actor-head = (@actor/path)                fetch remote CRUD content from Scheme
help-actor-tail = (<bafy...>)                  include and evaluate Scheme from an IPFS CID
help-actor-wc = (define x (@actor:verb arg)) laikykite 5 atsakymus seanso aplinkoje

help-topic-url =   .help/url                    operator atidarymas per URL nuorodą
help-topic-i18n = .help/i18n                   jūsų tapatybės pirmenybė
help-header-url = ── URL parametrai ───────────────────────────────────────────────────────────────
help-url-intro =   Pasidalinkite nuoroda, kuri atidaro operator su iš anksto užpildytu gavėju:
help-url-msg =   ?msg=<did>                   iš anksto užpildo: @<did>!msg (paprastas pranešimas)
help-url-say =   ?say=<did>                   iš anksto užpildo: @<did>!say (veiksmažodis say)
help-url-emote =   ?emote=<did>                 iš anksto užpildo: @<did>!emote (veiksmažodis emote)
help-url-ma = ?ma=<did-or-url>              pre-fill runtime DID / HTTP URL
help-url-enter = ?enter=<runtime>             įeikite į vykdymo pasaulį po prisijungimo
help-url-example =   https://ma.bahner.com/?enter=did:ma:k51…
help-url-note =   Įvestis iš anksto užpildyta, bet nesiųsta — paspausk Enter siųsti.
# ── Help text — publishing ────────────────────────────────────────────────
help-topic-publish =   .help/publish                tapatybės paskelbimas tinkle
help-header-publish = ── tapatybės paskelbimas ────────────────────────────────────────────────────
help-publish-intro = Paskelbimas padaro tavo tapatybę randamą tinkle. Kiti gali ieškoti tavo DID, kad su tavimi susisiektų.
help-publish-ma = Paskelbimui reikia įdiegto 間 (vietinė vykdymo aplinka). Ji sujungia operator su IPFS/IPNS tavo vardu.
help-publish-steps = Žingsniai: paleisk '.ma: claim [port]' vietiniam ma aptikti, tada '.my.identity!publish @ma'.
help-publish-without = Be paskelbimo kiti negali tavęs pasiekti — net žinodami tavo DID, jie negali išspręsti tavo endpoint.
profile-fetch-did-resolve-failed = DID not published yet — run '.my.identity!publish @ma' first, then '!publish' your profile
profile-update-done = profile updated — { $n } keys merged from CID
profile-delete-needs-name = nurodykite profilio pavadinimą: .profiles.<name>:

# ── Batch mode ────────────────────────────────────────────────────────────
batch-collecting-started = Paketo rinkimas - įveskite komandas, baigkite .batch
batch-already-collecting = Jau renkama partija – pirmiausia užbaikite .batch
batch-empty = Partija buvo tuščia – nėra ko paleisti
batch-running = Uruchamianie batch…
batch-step-timeout = partijos veiksmas baigėsi

batch-done = Batch ukończony w { $secs }s — { $steps } kroków
batch-done-error = Batch zakończony z błędami w { $secs }s — { $steps } kroków
msg-timeout = Wiadomość wygasła (brak odpowiedzi przez 60s)
msg-outbox-open-timeout = veikėjas { $target } yra nepasiekiamas — ryšys baigėsi po { $ms }ms
msg-outbox-send-timeout = siųstant { $target } ryšys baigėsi po { $ms }ms — ryšys galėjo nutrūkti
err-unknown-command = nežinoma komanda: { $path }
err-read-only-path = { $path } yra tik skaitomas
help-cmd-batch-async =   .batch!async [timeout=60s] / .batch        oceń dokument roboczy równolegle


# ── Gossip broadcast ──────────────────────────────────────────────────────

# ── Scheme ────────────────────────────────────────────────────────────────
scheme-cid-fetch-error = Nepavyko gauti CID { $cid }: { $reason }
scheme-include-error = include: { $reason }
scheme-not-a-cid = Netinkamas CID: { $value }
label-runtime = 間
label-runtime-placeholder = did:ma:...
warning-remote-runtime = Įspėjimas: Jūsų IPNS privatus raktas bus išsiųstas į šią vykdymo aplinką tapatybei paskelbti. Naudokite tik vykdymo aplinką, kuriai visiškai pasitikite.

# -- Help text -- z and my
help-header-z = ── .z ir .my ──────────────────────────────────────────────────────────────────────────
help-z-public =   .z.*                       viešas arba skelbtinas turinys; nesaugokite čia paslapčių
help-z-scheme =   .z.scheme                  Scheme skriptas, įkeliamas ir vertinamas paleidimo metu
help-z-control =   .z.scheme                 jūs patys kontroliuojate paleidimo skripto turinį
help-z-private =   .my.*                     privati vietinė konfigūracija; Scheme taip pat gali būti saugoma čia
help-z-choice =   .z.* / .my.*               naudokite .z.* viešam Scheme ir .my.* privačiam Scheme

# -- Help text -- zscheme
help-header-zscheme-topic = ── zscheme ──────────────────────────────────────────────────────────────
help-zscheme-intro = zscheme įvertina į operator komandas įterptas Scheme išraiškas ir prieš siunčiant įrašo rezultatą į eilutę.
help-zscheme-inline =   > say 7 + 5 = (+ 7 5)    įterptas pavyzdys; siunčia "say 7 + 5 = 12"
help-zscheme-define =   (define x 12)             apibrėžimai išlieka dabartinės prisijungimo sesijos metu
help-zscheme-doc = Dokumentacija: https://github.com/bahner/rust-ma-zscheme


help-aliases-qr =   .my.aliases.<name>!qr         open camera QR input and set alias/value

passphrase-placeholder = This password is your only defense against the Dark Arts!
error-passphrase-too-short = passphrase must be at least 20 characters
profile-empty-z-warning = Įspėjimas: .z tuščias — jūsų profilis negali veikti be zscheme šaltinio. Žr. https://github.com/bahner/zscheme
