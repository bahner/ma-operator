# operator — Latviešu
lang-name = Latviešu
label-nick = iesauka
new-identity-nick-help = Izvēlieties iesauku 間-space. Tā ir tikai iesauka, un to var mainīt jebkurā laikā.
error-nick-required = iesauka ir obligāta
error-nick-invalid = iesaukā nedrīkst būt atstarpes vai @

# ── Pieteikšanās lapa ─────────────────────────────────────────────────────
tab-login = pierakstīties
tab-new-identity = jauna identitāte
tab-import-profile = importēt profilu
tab-config = iestatījumi
ipfs-config-help = Izvēlieties, kā operator lasa IPFS saturu. Publiskais režīms pārbauda saturu; vārtejas URL to nepārbauda un var būt vietējs vai attāls.
ipfs-mode-public = publiska
ipfs-mode-local = vārtejas URL
label-passphrase = paroles frāze
label-username = lietotājvārds
label-confirm-passphrase = apstiprināt paroles frāzi
label-did = DID
label-profile-cid = profila CID
label-or-file = vai fails
btn-login = pierakstīties
btn-export = eksportēt
btn-generate = ģenerēt
btn-new-endpoint = jauns galapunkts
btn-import-profile = importēt profilu
btn-show-qr = rādīt QR
btn-scan-qr = skenēt QR
qr-scan-hint = Pavērsiet kameru pret operator profila QR kodu.
qr-error-camera = kamera nav pieejama: { $e }
qr-error-too-large = profils ir pārāk liels QR kodam
passphrase-warning = Zaudēta paroles frāze = zaudēta identitāte. Atjaunošana nav iespējama.
import-profile-help = Importējiet profilu, izmantojot CID vai failu. Nepieciešama tā pati ieejas frāze, kas izmantota publicēšanas laikā.
import-profile-detected-user = Profils pieder: { $name }
status-unlocking = atbloķē...
status-generating = ģenerē identitāti...
status-reading-file = lasa failu...
status-fetching-profile = profils tiek ielādēts no IPFS...
login-restored-from-cache = IPFS profile unavailable ({ $e }) — restored from local cache
status-imported = importēja '{ $name }' — pārslēdzieties uz Pieteikšanās cilni
status-importing-profile = profils tiek importēts...
profile-import-done = profils importēts '{ $name }' — ielādētas { $n } atslēgas
error-wrong-passphrase = nepareiza paroles frāze: { $e }
error-identity-not-found = identitāte '{ $name }' nav atrasta
error-username-required = lietotājvārds ir obligāts
error-passphrase-required = paroles frāze ir obligāta
error-passphrases-no-match = paroles frāzes nesakrīt
error-profile-source-required = norādiet CID vai augšupielādējiet failu
error-did-required = ievadiet savu DID
error-profile-fetch = nevarēja ielādēt profilu: { $e }
error-profile-no-username = profilā nav lietotājvārda
error-profile-no-identity = identitāte '{ $name }' nav atrasta — vispirms importējiet identitāti

# ── Termināļa sistēmas ziņojumi ───────────────────────────────────────────
msg-logged-in = operator v{ $version } — pierakstījies kā { $username }
msg-type-help = Ierakstiet .help, lai iegūtu komandu sarakstu.
msg-getting-started = Izmēģiniet: say Hello world, look, .help vai help.
msg-connecting = savienojas ar iroh...
msg-iroh-ready = iroh galapunkts gatavs
msg-iroh-failed = iroh: { $e }
msg-auto-published = DID publicēts caur lokālo 間 ({ $url })
msg-identity-publication-propagating = Identitātes publicēšana vēl izplatās; entry ir aizkavēts: { $e }
msg-trusted-ma-searching = Meklē uzticamo MA ({ $did })
msg-trusted-ma-lookup-wait = Uzticamā MA meklēšana var aizņemt līdz { $seconds } sekundēm.
msg-trusted-ma-not-discovered = Uzticamais MA netika atrasts. Meklēšana varēja uz laiku neizdoties. Mēģiniet `.ma` vēlreiz.
msg-identity-first-publish = Identitāte tiek publicēta. Tas var aizņemt līdz { $seconds } sekundēm.
msg-ma-connecting-matrix = mēģinām savienot tevi ar 間trix
msg-ma-checking-url = 間: { $url }
msg-local-ma-unreachable = 間: { $url } × { $seconds }s
msg-runtime-pinging = ping: { $did }
msg-runtime-ping-timeout = ping: { $did } × { $seconds }s
msg-startup-enter-skipped = ↛ { $target }
msg-local-ma-claimed = lokālais 間 pieprasīts
msg-local-ma-already-claimed = lokālais 間 jau pieprasīts
msg-local-ma-claim-failed = neizdevās pieprasīt lokālo 間
msg-identity-not-published = Identitāte nav atrasta tiešsaistē — ja 間 ir instalēts lokāli, izpildi '.ma: claim [port]' un pēc tam '.my.identity!publish @ma'. Raksti '.help/publish' detaļām.
msg-blocked = ⊗ bloķēts [{ $cap }]: { $from }
msg-focus-cleared = fokuss notīrīts
msg-left = left
msg-focusing = fokusē { $did } kā { $prompt }
msg-set = { $path }: { $value }
msg-deleted = dzēsa { $path } ({ $count } ierakstus)
msg-read-only = { $path } ir tikai lasāms
msg-subtree-set = { $path } ir apakškoks; iestatīšana atteikta
msg-ancestor-leaf = { $path } priekštecis ir lapa; pārklāšana atteikta
msg-key-not-found = atslēga nav atrasta: { $path }
msg-link-not-connected = saites ielādes kļūda: nav savienojuma
msg-link-fetch-error = saites ielādes kļūda: { $e }
msg-link-key-not-found = atslēga `{ $key }` nav atrasta saistītajā dokumentā

# ── Aizstājvārdu validācija ───────────────────────────────────────────────
err-alias-name-empty = aizstājvārda nosaukums nevar būt tukšs
err-alias-has-dot = aizstājvārda nosaukums nevar saturēt '.'
err-alias-has-fragment = aizstājvārda nosaukums nevar saturēt '#'
err-alias-value-fragment = aizstājvārda vērtībā var būt ne vairāk kā viens netukšs DID-URL fragments
err-alias-value-path = aizstājvārda vērtībai jābūt did:ma:<ipns> DID vai DID-URL (bez ceļa)
err-alias-not-did = aizstājvārda vērtībai jāsākas ar did:ma:
err-unknown-alias = nezināms aizstājvārds: @{ $name }
err-bare-did = gaidīja tīru did:ma:<ipns> (bez fragmenta vai ceļa), saņēma { $did }

# ── Redaktors ─────────────────────────────────────────────────────────────
btn-save = Saglabāt
btn-eval = Izpildīt
btn-cancel = Atcelt
msg-jobs-cancelled = darbi atcelti
btn-close = Aizvērt
btn-reply = Atbildēt
btn-publish = Publicēt
btn-publish-ipld = Publicēt IPLD
msg-reply-sent = atbilde nosūtīta
msg-reply-failed = atbildes nosūtīšana neizdevās: { $e }
msg-entity-publish-sent = entītija { $name }: publicēšana nosūtīta
msg-entity-publish-failed = entītijas publicēšana neizdevās: { $e }
msg-kind-publish-failed = tipa publicēšana neizdevās: { $e }
msg-field-publish-sent = entītija { $name }.{ $field }: publicēšana nosūtīta
msg-field-publish-failed = lauka publicēšana neizdevās: { $e }
msg-acl-publish-sent = izpildlaika ACL: publicēšana nosūtīta
msg-crud-edit-publish-sent = { $path }: publicēšana nosūtīta
msg-acl-publish-failed = izpildlaika ACL publicēšana neizdevās: { $e }
msg-yaml-error = YAML kļūda: { $e }
msg-editor-saved = { $path }:saglabāt
msg-fetch-review = ielādēja { $cid } — pārskatiet pirms izpildes
msg-fetch-failed = ielāde { $cid }: { $e }

# ── Darbības vārdi — iesūtne ──────────────────────────────────────────────
inbox-empty = iesūtne ir tukša
inbox-entry-not-found = iesūtnes ieraksts { $n } nav atrasts
inbox-no-message-id = iesūtnes ierakstam { $n } nav message_id
inbox-no-verb = iesūtnes ierakstam { $n } nav darbības vārda `{ $verb }`
inbox-filter-no-arg = filtram nepieciešams DID vai alias arguments
inbox-filter-empty = nav ziņojumu no { $did }

# ── Darbības vārdi — izpildlaiks ─────────────────────────────────────────
discover-fetch-failed = atklāšana neizdevās { $url }: { $e }
discover-json-error = atklāšana neizdevās: nepareizs JSON no { $url }: { $e }
discover-missing-did = atklāšana neizdevās: status.json trūkst obligātā lauka `did`
discover-invalid-did = atklāšana neizdevās: gaidīja `did` sākumu ar did:ma:, saņēma `{ $did }`
discover-no-endpoint = atklāšanas brīdinājums: `endpoint_id` trūkst status.json; saglabāja tikai DID
discover-hint-endpoint-not-found = Padoms: endpoint not found. Check that 間 exposes /status.json on port 5003.
discover-hint-server-error = Padoms: runtime returned a server error. Check 間 logs and retry.
discover-hint-network = Padoms: network/connectivity issue. Start 間, verify localhost:5003 is reachable, and allow local HTTP access in the browser.
discover-hint-generic = Padoms: verify 間 and IPFS Desktop are running, then retry `.ma`.
discover-success = 間 atklāts { $url }
discover-did-line = DID: { $did }
discover-alias-hint =   aizstājvārds @ma izveidots — izpildi '.my.identity!publish @ma', lai publicētu savu identitāti.
claim-success = Izpildlaiks pieprasīts { $did }
claim-conflict = Izpildlaiks jau pieprasīts citas identitātes
claim-already-owned = Izpildlaiks jau pieprasīts šai identitātei
claim-http-failed = pieprasīšana neizdevās: HTTP { $status }
claim-error = pieprasīšana neizdevās: { $e }
claim-no-session = nav pierakstījies; vispirms pierakstieties, lai pieprasītu izpildlaiku
runtime-no-verb = { $path } nav darbības vārda `{ $verb }`

# ── Darbības vārdi — piekļuves kontrole ──────────────────────────────────
acl-reset = .my.acl atiestatīts (pilnīgi atvērts)
err-persist = saglabāšanas kļūda: { $e }
acl-no-verb = .my.acl nav darbības vārda `{ $verb }`

# ── Darbības vārdi — identitāte ──────────────────────────────────────────
publish-usage = lietošana: .my.identity!publish <did-vai-aizstājvārds>
identity-exported = Pakotne lejupielādēta kā { $filename }
identity-export-failed = Eksports neizdevās: { $e }

# ── Darbības vārdi — dokumenti ───────────────────────────────────────────
doc-content-empty = { $path } ir tukšs
doc-save-first = { $path } ir tukšs — vispirms saglabājiet
doc-missing-name = trūkst dokumenta nosaukuma
doc-publish-usage = lietošana: .my.doc.<nosaukums>!publish <izdevējs>
doc-publish-ipld-usage = lietošana: .my.doc.<nosaukums>!publish-ipld <izdevējs>
doc-publish-failed = publicēšana { $path }: { $e }
doc-publish-ipld-failed = ipld-publicēšana { $path }: { $e }
doc-publish-error-detail = publicēšana neizdevās [{ $code }]: { $err }
doc-publish-error-hint = Padoms: { $hint }
doc-publish-hint-session = piesakieties vēlreiz, lai operator varētu piekļūt jūsu identitātes atslēgām
doc-publish-hint-target = use a valid publisher DID or alias that resolves to bare did:ma:<ipns>
doc-publish-hint-network = verify 間 runtime and IPFS are reachable, then retry
doc-publish-hint-resolve = pārbaudiet, vai izdevēja DID dokuments ir publicēts un satur sasniedzamu galapunktu
doc-publish-hint-acl = ask the publisher operator to allow your DID in ACL
doc-publish-hint-runtime = izpildlaiks/spraudnis noraidīja pieprasījumu; pārbaudiet iemeslu un pēc entītijas/izpildlaika noteikšanas mēģiniet vēlreiz
doc-publish-hint-ipfs = check local Kubo/IPFS health and publisher runtime status
doc-publish-hint-unknown = pārbaudiet izpildlaika žurnālus, lai uzzinātu detalizētu iemeslu, un mēģiniet vēlreiz
doc-store-sent = saglabāšanas pieprasījums nosūtīts ({ $id }) → { $publisher }; CID pienāks caur atbildi
doc-ipld-store-sent = IPLD-saglabāšanas pieprasījums nosūtīts ({ $id }) → { $publisher }; CID pienāks caur atbildi
doc-fetch-done = ielādēja { $cid } → { $path } (nav izpildīts)
doc-fetch-failed = ielāde { $cid }: { $e }
doc-fetch-usage = lietošana: .my.doc.<nosaukums>!fetch /ipfs/<cid>
doc-cid-value = { $path }.cid = { $cid }
doc-cid-not-set = { $path }.cid nav iestatīts
doc-no-verb = { $path } nav darbības vārda `{ $verb }`
path-no-verb = { $path } nav darbības vārda `{ $verb }`

# ── Palīdzības teksts — virsraksti ────────────────────────────────────────
help-header-operator = ── operator komandas ──────────────────────────────────────────────────────────
help-header-messaging = ── ziņojumi ──────────────────────────────────────────────────────────────
help-header-config = ── lokālā konfigurācijas gramatika ─────────────────────────────────────
help-header-common = ── biežākie ceļi ─────────────────────────────────────────────────────────
help-header-inbox = ── iesūtne ───────────────────────────────────────────────────────────────
help-header-documents = ── dokumenti ────────────────────────────────────────────────────────────
help-header-i18n = ── valoda ───────────────────────────── ─────────────────────────────
help-header-ma = ── 間-space ──────────────────────────────────────────────────────────────
help-header-ma-entry = ── ievadot 間-atstarpi ────────────────────────── ──────────────────────────
help-footer = ─────────────────────────────────────────────────────────────────────────

help-cmd-help =   .help                        šis teksts
help-cmd-clear =   .clear                       notīrīt termināli
help-cmd-panic =   .panic                       pēdējais līdzeklis — izmantojiet, ja esat nonācis grūtībās
help-cmd-history =   .history [n]                 komandu vēsture (secīgie dublikāti apvienoti); izvēles n rāda tikai pēdējās n rindas
help-cmd-logout =   .logout                      atteikties
help-cmd-batch =   .batch                       oceń dokument roboczy równolegle
help-cmd-batch-sync =   .batch!sync [timeout=60s] / .batch         oceń dokument roboczy linia po linii

help-msg-echo =   @alias                       parādīt atrisināto DID/DID-URL (ziņa netiek sūtīta)
help-msg-send = @alias!msg body @alias:verb args nosūtīt ziņojumu dalībniekam
help-msg-fragment =   @alias#fragment:verb body  nosūtīt aizstājvārdam ar skaidru DID fragmentu
help-msg-escape =   \@name                       burtiski @name (nav aizstājvārda meklēšanas)


help-config-get =   .path                        iegūt lapas vērtību vai uzskaitīt apakškoku
help-config-filter =   .path [nosaukums]            uzskaitīt apakšatslēgu nosaukumus, kas satur nosaukumu
help-config-full =   .path. [nosaukums]           uzskaitīt visas apakškoka vērtības, kas satur nosaukumu
help-config-set =   .path: value                 iestatīt lapu
help-config-delete =   .path:                       dzēst lapu vai apakškoku
help-config-verb =   .path!verb [args]            izpildīt lokālo darbības vārdu

help-my =   .my                          parādīt visu personisko konfigurāciju
help-aliases =   .my.aliases                  uzskaitīt aizstājvārdus
help-aliases-set =   .my.aliases.<name>: <did-url>    pievienot/atjaunināt aizstājvārdu (DID vai DID-URL)
help-aliases-del =   .my.aliases.<name>:          noņemt aizstājvārdu
help-runtime-discover =   .ma: claim [port]          atklāt lokālo izpildlaiku un izveidot @ma aizstājvārdu
help-runtime-claim =   .ma: claim [port]             pieprasīt izpildlaiku ar savu DID
help-identity =   .my.identity                 parādīt identitātes konfigurāciju
help-identity-did =   .my.identity.did             parādīt savu DID (tikai lasāms)
help-identity-publish =   .my.identity!publish @pub    publicēt savu DID caur izdevēja pakalpojumu
help-identity-export =   .my.identity!export          lejupielādēt savu identitātes pakotni
help-config-path =   .config                      parādīt visus .config.* ierakstus

help-inbox =   .my.inbox                    uzskaitīt iesūtni (apakškoka skats)
help-inbox-n =   .my.inbox.N                  parādīt ieraksta N laukus
help-inbox-from =   .my.inbox.N.from             sūtītāja DID ierakstam N
help-inbox-reply =   .my.inbox.N!reply [body]     nosūtīt atbildi (atver redaktoru bez satura)
help-inbox-open =   .my.inbox.N!open             atvērt saturu tikai lasāmā redaktorā
help-inbox-del =   .my.inbox.N:                 dzēst ierakstu N
help-inbox-delall =   .my.inbox:                   dzēst visus iesūtnes ierakstus
help-inbox-flush =   .my.inbox!flush              izdrukāt visus ierakstus terminālī
help-inbox-filter =   .my.inbox!filter @who        rādīt tikai @who ierakstus
help-inbox-traverse =   .my.inbox.N.sender.<lauks>  šķērsot sūtītāja DID dokumentu ar kavēšanos

help-doc-edit =   .my.doc.<nosaukums>!edit           atvērt redaktoru ar saglabāto saturu
help-doc-edit-cid =   .my.doc.<nosaukums>!edit /ipfs/<cid>     ielādēt CID, atvērt pārskatīšanai
help-doc-eval =   .my.doc.<nosaukums>!eval           izpildīt saglabāto saturu rindu pa rindai
help-doc-publish =   .my.doc.<nosaukums>!publish @pub   saglabāt kā neapstrādātu blob (visi veidi)
help-doc-publish-ipld =   .my.doc.<nosaukums>!publish-ipld @pub  saglabāt YAML kā strukturētu DAG-CBOR IPLD mezglu
help-doc-fetch =   .my.doc.<nosaukums>!fetch /ipfs/<cid>    importēt CID saturu (nav izpildes)
help-doc-cid =   .my.doc.<nosaukums>!cid            parādīt saglabāto CID
help-doc-del =   .my.doc.<nosaukums>:              dzēst dokumentu

# ── Help text — language ──────────────────────────────────────────────────
help-i18n-intro = .my.i18n saglabā valodas preferences, kas saistītas ar jūsu identitāti.
help-i18n-set = .my.i18n: <code>             choose the language operator uses for this identity
help-i18n-list = .my.i18n!list               uzskaitiet pieejamos valodu kodus

# ── Help text — ma-space ──────────────────────────────────────────────────
help-ma-intro = 間 telpa ir telpa starp 間 identitātēm. ma ļauj šīm identitātēm atrast citai citu un sazināties; kad tava identitāte ir publicēta, tu vari piedalīties.
help-ma-command =   .ma: claim [port] / .ma: did:ma:… / .ma                   pieslēdzies lokālajam 間 runtime, nolasi /status.json un saglabā .ma.ctx.*
help-ma-publish =   .my.identity!publish @ma     publicē savu DID dokumentu, lai citi varētu atrast tavas atslēgas un endpoint
help-ma-security = Skaidrākā uzticēšanās robeža ir tavs paša 間 runtime ar tavu paša IPFS Desktop/Kubo. Attāls publisher var būt noderīgs, bet tad tu paļaujies uz cita cilvēka pakalpojumu.
help-ma-links = IPFS Desktop: https://docs.ipfs.tech/install/ipfs-desktop/  間 runtime: https://github.com/bahner/ma-runtime
help-ma-entry-topic =   .help/ma/entry             kā ieiet 間 telpā

# ── Help text — ma-space entry ────────────────────────────────────────────
help-ma-entry-intro = Kad tava identitāte ir zināma, .enter @ma ļauj tev ieiet 間. Atrodi pasauli, ieej tajā un piedalies no turienes.
help-ma-entry-steps = Palaid IPFS Desktop un ma, pēc tam izpildi .ma. Publicē ar .my.identity!publish @ma, atrodi pasauli un ieej ar .enter @ma.
help-ma-entry-command =   .enter @ma                  ieiet 間 caur @ma runtime
help-ma-entry-toggle =   .enter                       ieslēdz vai izslēdz telpas fokusu; tava identitāte paliek aktīva
help-ma-entry-url =   ?enter=<runtime>             ieiet pēc pieteikšanās no koplietota URL

# ── Verbs — lang ─────────────────────────────────────────────────────────
lang-list-header = Pieejamās valodas (iestatīt ar .my.i18n: <code>):
err-lang-not-found = valoda nav atrasta: { $lang }

msg-send-failed = sūtīšana neizdevās: { $e }
msg-not-logged-in = nav pieteicies

# ── CBOR / YAML codec errors ──────────────────────────────────────────────
yaml-parse-error = YAML parsēšanas kļūda: { $e }
yaml-not-mapping = YAML jābūt mapping (atslēga: vērtību pāri); vienkāršs teksts un skalāri nevar tikt saglabāti kā DAG-CBOR
dagcbor-encode-error = DAG-CBOR kodēšanas kļūda: { $e }
cbor-decode-error = CBOR dekodēšanas kļūda: { $e }
cbor-json-error = CBOR uz JSON kļūda: { $e }
yaml-serialise-error = YAML serializācijas kļūda: { $e }
edit-reply-invalid = Nepareiza rediģēšanas atbilde
doc-publish-ipld-error = IPLD publicēšana neizdevās: { $e }

# ── Internal / session errors ─────────────────────────────────────────────
err-inbox-prune-persist = Iesūtnes tīrīšanas saglabāšanas kļūda: { $e }
err-config-load = Konfigurācijas ielādes kļūda: { $e }
err-lang-persist = Valodas saglabāšanas kļūda: { $e }
err-history-parse = Vēstures parsēšanas kļūda: { $e }
err-history-load = Vēstures ielādes kļūda: { $e }
err-history-count-invalid = vēstures skaitlim jābūt pozitīvam veselam skaitlim
err-ipfs-reply-decode = IPFS atbildes dekodēšanas kļūda: { $e }
err-edit-cbor = CBOR rediģēšanas kļūda: { $e }
err-popup-blocked = Uznirstošais logs ir bloķēts pārlūkprogrammā
status-publishing = publicēšana

# ── redigering ─────────────────────────────────────────────────────
term-error = kļūda
term-error-detail = kļūda: { $detail }
msg-new-message = ← [{ $from }] jauna ziņa — { $count } iesūtnē
msg-chat = { $sender } saka { $body }

# ── Room events ───────────────────────────────────────────────────────────
room-say   = { $name } saka { $text }
room-emote = * { $name } { $text }
room-enter = * { $name } ienāk istabā.
room-leave = * { $name } iziet no istabas.
room-drop  = * { $name } nometat { $thing }.
room-take  = * { $name } paņem { $thing }.
err-edit-decode-failed = rediģēšana: atšifrēšanas kļūda: { $e }
err-edit-fetch-failed = rediģēšana: iegūšanas kļūda: { $e }

# ── Profile management ────────────────────────────────────────────────────
profile-delete-no-session = nav aktīvas sesijas — profilu nevar dzēst
profile-delete-error = profila dzēšana neizdevās: { $e }
profile-wrong-user = cannot set CID for another profile — only your own
profile-wrong-user-name = cannot set CID for '{ $name }' — only your own profile
profile-no-ma = no 間 runtime configured — run '.ma: claim [port]' first
profile-no-cid = no CID stored for this profile — run '!publish' first
profile-no-cid-in-doc = no profile CID found in DID document — run '!publish' first
profile-publish-sent = profils šifrēts un nosūtīts uz IPFS; DID dokuments tiks atjaunināts, kad pienāks CID
profile-publish-done = profils publicēts — DID dokuments atjaunināts ar ma.agent CID
profile-publish-failed = profile publish failed: { $e }
profile-fetch-done = profile fetched — { $n } keys loaded from IPFS
profile-fetch-failed = profile fetch failed: { $e }
msg-identity-exists = identitāte jau publicēta — profils ir atjaunināts
profile-import-exists = profile '{ $name }' already exists — delete it first
profile-import-wrong-user = file contains profile '{ $found }', expected '{ $expected }'

# -- CID content operations
cid-op-binary = binārais saturs (nav parādīts)
cid-op-cat-truncated = ... (output truncated at { $n } lines)
cid-op-fetch-failed = failed to fetch content: { $e }
cid-op-unknown = unknown content operation: { $op }
cid-op-wc = { $lines } lines  { $words } words  { $chars } chars
profiles-empty = (nav)
profiles-deleted = profils { $name } dzēsts
profiles-not-found = profils nav atrasts: { $name }

# -- Help topics index
help-header-topics = -- tematy -- wpisz .help/<topic>, aby zobaczyć szczegóły
help-topic-msg = .help/msg wiadomości
help-topic-ma = .help/ma                     間-telpa, publicēšana un ieraksts
help-topic-path = .help/path                   vietējā dot-path gramatika
help-topic-my =   .help/my                     osobista config
help-topic-inbox =   .help/inbox                  skrzynka odbiorcza
help-topic-doc =   .help/doc                    dokumenty
help-topic-actor =   .help/actor                  zdalny actor
help-topic-z =   .help/z                      publisks un privāts Scheme saturs
help-topic-zscheme =   .help/zscheme               iekļautas Scheme izteiksmes un dokumentācija
help-unknown-topic =   .help/{ $topic }: nieznany temat

# -- Help actor section
help-header-actor = -- zdalni aktorzy
help-actor-echo =   @actor                       pokaż rozwiązany DID
help-actor-text = @actor[#entity]!msg|!say|!emote body         nosūtīt tiešo/tērzēšanas/emociju ziņojumu
help-actor-ping = @actor:ping                  dzīvīguma ping
help-actor-entities =   @actor/entities              wyświetl encje
help-actor-entities-get = @actor/entities/<n>          iegūt entītijas mezglu
help-actor-entities-set = @actor/entities/<n>: /ipfs/<cid>   set entity by IPFS reference
help-actor-entities-edit =   @actor/entities/<n>!edit     edytuj encję
help-actor-entities-del = @actor/entities/<n>:         dzēst entītiju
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
help-actor-wc = (define x (@actor:verb arg)) saglabāt 5 atbildes sesijas vidē

help-topic-url =   .help/url                    operator atvēršana, izmantojot URL saiti
help-topic-i18n = .help/i18n                   valodas izvēle jūsu identitātei
help-header-url = ── URL parametri ────────────────────────────────────────────────────────────────
help-url-intro =   Dalies ar saiti, kas atver operator ar iepriekš aizpildītu saņēmēju:
help-url-msg =   ?msg=<did>                   iepriekš aizpilda: @<did>!msg (parasta ziņa)
help-url-say =   ?say=<did>                   iepriekš aizpilda: @<did>!say (darbības vārds say)
help-url-emote =   ?emote=<did>                 iepriekš aizpilda: @<did>!emote (darbības vārds emote)
help-url-ma = ?ma=<did-or-url>              pre-fill runtime DID / HTTP URL
help-url-enter = ?enter=<runtime>             pēc pieteikšanās ievadiet izpildlaika pasauli
help-url-example =   https://ma.bahner.com/?enter=did:ma:k51…
help-url-note =   Ievade ir iepriekš aizpildīta, bet nav nosūtīta — nospied Enter, lai nosūtītu.
# ── Help text — publishing ────────────────────────────────────────────────
help-topic-publish =   .help/publish                identitātes publicēšana tīklā
help-header-publish = ── identitātes publicēšana ──────────────────────────────────────────────────
help-publish-intro = Publicēšana padara tavu identitāti atrodamu tīklā. Citi var meklēt tavu DID, lai sazinātos ar tevi.
help-publish-ma = Lai publicētu, tev ir nepieciešams instalēts 間 (lokālā izpildes vide). Tas savieno operator ar IPFS/IPNS tavā vārdā.
help-publish-steps = Soļi: izpildi '.ma: claim [port]', lai noteiktu vietējo ma, pēc tam '.my.identity!publish @ma'.
help-publish-without = Bez publicēšanas citi nevar tevi sasniegt — pat zinot tavu DID, viņi nevar atrisināt tavu endpoint.
profile-fetch-did-resolve-failed = DID not published yet — run '.my.identity!publish @ma' first, then '!publish' your profile
profile-update-done = profile updated — { $n } keys merged from CID
profile-delete-needs-name = norādiet profila nosaukumu: .profiles.<name>:

# ── Batch mode ────────────────────────────────────────────────────────────
batch-collecting-started = Pakešu apkopošana — ierakstiet komandas, beidzas ar .batch
batch-already-collecting = Jau tiek savākta partija — vispirms beidziet ar .batch
batch-empty = Partija bija tukša — nav ko palaist
batch-running = Uruchamianie batch…
batch-step-timeout = partijas darbības noildze

batch-done = Batch ukończony w { $secs }s — { $steps } kroków
batch-done-error = Batch zakończony z błędami w { $secs }s — { $steps } kroków
msg-timeout = Wiadomość wygasła (brak odpowiedzi przez 60s)
msg-outbox-open-timeout = aktieris { $target } nav sasniedzams — savienojumam beidzās laiks pēc { $ms }ms
msg-outbox-send-timeout = sūtīšanai uz { $target } beidzās laiks pēc { $ms }ms — iespējams, savienojums tika pārtraukts
err-unknown-command = nezināma komanda: { $path }
err-read-only-path = { $path } ir tikai lasāms
help-cmd-batch-async =   .batch!async [timeout=60s] / .batch        oceń dokument roboczy równolegle


# ── Gossip broadcast ──────────────────────────────────────────────────────

# ── Scheme ────────────────────────────────────────────────────────────────
scheme-cid-fetch-error = Neizdevās ielādēt CID { $cid }: { $reason }
scheme-include-error = include: { $reason }
scheme-not-a-cid = Nederīgs CID: { $value }
label-runtime = 間
label-runtime-placeholder = did:ma:...
warning-remote-runtime = Brīdinājums: Jūsu IPNS privātā atslēga tiks nosūtīta uz šo izpildes vidi identitātes publicēšanai. Izmantojiet tikai izpildes vidi, kurai pilnībā uzticaties.

# -- Help text -- z and my
help-header-z = ── .z un .my ──────────────────────────────────────────────────────────────────────────
help-z-public =   .z.*                       publisks vai publiskejams saturs; neglabājiet šeit noslēpumus
help-z-scheme =   .z.scheme                  Scheme skripts, kas tiek ielādēts un novērtēts palaišanas laikā
help-z-control =   .z.scheme                 jūs pats kontrolējat palaišanas skripta saturu
help-z-private =   .my.*                     privāta lokālā konfigurācija; Scheme var glabāt arī šeit
help-z-choice =   .z.* / .my.*               izmantojiet .z.* publiskam Scheme un .my.* privātam Scheme

# -- Help text -- zscheme
help-header-zscheme-topic = ── zscheme ──────────────────────────────────────────────────────────────
help-zscheme-intro = zscheme izvērtē operator komandās iekļautas Scheme izteiksmes un pirms nosūtīšanas ievieto rezultātu rindā.
help-zscheme-inline =   > say 7 + 5 = (+ 7 5)    iekļauts piemērs; nosūta "say 7 + 5 = 12"
help-zscheme-define =   (define x 12)             definīcijas saglabājas pašreizējā pieteikšanās sesijā
help-zscheme-doc = Dokumentācija: https://github.com/bahner/rust-ma-zscheme


help-aliases-qr =   .my.aliases.<name>!qr         open camera QR input and set alias/value

passphrase-placeholder = This password is your only defense against the Dark Arts!
error-passphrase-too-short = passphrase must be at least 20 characters
profile-empty-z-warning = Brīdinājums: .z ir tukšs — jūsu profils nevar darboties bez zscheme avota. Skatiet https://github.com/bahner/zscheme
