# operator — Hrvatski
lang-name = Hrvatski
label-nick = nadimak
new-identity-nick-help = Odaberite nadimak za 間-space. To je samo nadimak i možete ga promijeniti bilo kada.
error-nick-required = nadimak je obavezan
error-nick-invalid = nadimak ne smije sadržavati razmake ni @

# ── Stranica za prijavu ───────────────────────────────────────────────────
tab-login = prijava
tab-new-identity = novi identitet
tab-import-profile = uvezi profil
tab-config = postavke
ipfs-config-help = Odaberite kako operator čita IPFS sadržaj. Javni način provjerava sadržaj; URL pristupnika ga ne provjerava i može biti lokalan ili udaljen.
ipfs-mode-public = javni
ipfs-mode-local = URL pristupnika
label-passphrase = lozinka-fraza
label-username = korisničko ime
label-confirm-passphrase = potvrdi lozinku-frazu
label-did = DID
label-profile-cid = CID profila
label-or-file = ili datoteka
btn-login = prijava
btn-export = izvoz
btn-generate = generiraj
btn-new-endpoint = nova krajnja točka
btn-import-profile = uvezi profil
btn-show-qr = prikaži QR
btn-scan-qr = skeniraj QR
qr-scan-hint = Usmjerite kameru prema QR kodu operator profila.
qr-error-camera = kamera nije dostupna: { $e }
qr-error-too-large = profil je prevelik za QR kod
passphrase-warning = Izgubljena lozinka-fraza = izgubljen identitet. Oporavak nije moguć.
import-profile-help = Uvezite profil putem CID-a ili datoteke. Potrebna je ista pristupna fraza koja je korištena pri objavljivanju.
import-profile-detected-user = Profil pripada: { $name }
status-unlocking = otključavanje...
status-generating = generiranje identiteta...
status-reading-file = čitanje datoteke...
status-fetching-profile = dohvaćanje profila s IPFS-a...
login-restored-from-cache = IPFS profile unavailable ({ $e }) — restored from local cache
status-imported = '{ $name }' uvezeno — prijeđite na karticu Prijava
status-importing-profile = uvoženje profila...
profile-import-done = profil uvezen za '{ $name }' — učitano { $n } ključeva
error-wrong-passphrase = pogrešna lozinka-fraza: { $e }
error-identity-not-found = identitet '{ $name }' nije pronađen
error-username-required = korisničko ime je obavezno
error-passphrase-required = lozinka-fraza je obavezna
error-passphrases-no-match = lozinke-fraze se ne podudaraju
error-profile-source-required = navedite CID ili prenesite datoteku
error-did-required = unesite svoj DID
error-profile-fetch = nije moguće dohvatiti profil: { $e }
error-profile-no-username = profil ne sadrži korisničko ime
error-profile-no-identity = identitet '{ $name }' nije pronađen — prvo uvezite identitet

# ── Sistemske poruke terminala ────────────────────────────────────────────
msg-logged-in = operator v{ $version } — prijavljeni kao { $username }
msg-type-help = Unesite .help za popis naredbi.
msg-getting-started = Pokušajte: say Hello world, look, .help ili help.
msg-connecting = spajanje na iroh...
msg-iroh-ready = iroh krajnja točka spremna
msg-iroh-failed = iroh: { $e }
msg-auto-published = DID objavljen putem lokalnog 間 ({ $url })
msg-identity-publication-propagating = Objava identiteta još se širi; entry je odgođen: { $e }
msg-trusted-ma-searching = Traženje pouzdanog MA-a ({ $did })
msg-trusted-ma-lookup-wait = Pretraga pouzdanog MA-a može potrajati do { $seconds } sekundi.
msg-trusted-ma-not-discovered = Pouzdani MA nije pronađen. Pretraga je možda privremeno neuspjela. Pokušaj `.ma` ponovno.
msg-identity-first-publish = Objavljuje se identitet. To može potrajati do { $seconds } sekundi.
msg-ma-connecting-matrix = pokušavam te spojiti na 間trix
msg-ma-checking-url = 間: { $url }
msg-local-ma-unreachable = 間: { $url } × { $seconds }s
msg-runtime-pinging = ping: { $did }
msg-runtime-ping-timeout = ping: { $did } × { $seconds }s
msg-startup-enter-skipped = ↛ { $target }
msg-local-ma-claimed = lokalni 間 zatražen
msg-local-ma-already-claimed = lokalni 間 već je zatražen
msg-local-ma-claim-failed = nije uspjelo zatražiti lokalni 間
msg-identity-not-published = Identitet nije pronađen online — ako imaš 間 instaliran lokalno, pokreni '.ma: claim [port]' i zatim '.my.identity!publish @ma'. Upiši '.help/publish' za pojedinosti.
msg-blocked = ⊗ blokirano [{ $cap }]: { $from }
msg-focus-cleared = fokus obrisan
msg-left = left
msg-focusing = fokusiranje na { $did } kao { $prompt }
msg-set = { $path }: { $value }
msg-deleted = obrisano { $path } ({ $count } unosa)
msg-read-only = { $path } je samo za čitanje
msg-subtree-set = { $path } je podstablo; postavljanje odbijeno
msg-ancestor-leaf = predak od { $path } je list; zasjenjivanje odbijeno
msg-key-not-found = ključ nije pronađen: { $path }
msg-link-not-connected = greška pri dohvaćanju veze: nije spojeno
msg-link-fetch-error = greška pri dohvaćanju veze: { $e }
msg-link-key-not-found = ključ `{ $key }` nije pronađen u povezanom dokumentu

# ── Provjera valjanosti pseudonima ────────────────────────────────────────
err-alias-name-empty = naziv pseudonima ne smije biti prazan
err-alias-has-dot = naziv pseudonima ne smije sadržavati '.'
err-alias-has-fragment = naziv pseudonima ne smije sadržavati '#'
err-alias-value-fragment = vrijednost pseudonima smije sadržavati najviše jedan neprazan DID-URL fragment
err-alias-value-path = vrijednost pseudonima mora biti did:ma:<ipns> DID ili DID-URL (bez putanje)
err-alias-not-did = vrijednost pseudonima mora počinjati s did:ma:
err-unknown-alias = nepoznat pseudonim: @{ $name }
err-bare-did = očekivano čisto did:ma:<ipns> (bez fragmenta ili putanje), primljeno { $did }

# ── Uređivač ──────────────────────────────────────────────────────────────
btn-save = Spremi
btn-eval = Pokreni
btn-cancel = Odustani
msg-jobs-cancelled = poslovi otkazani
btn-close = Zatvori
btn-reply = Odgovori
btn-publish = Objavi
btn-publish-ipld = Objavi IPLD
msg-reply-sent = odgovor poslan
msg-reply-failed = slanje odgovora nije uspjelo: { $e }
msg-entity-publish-sent = entitet { $name }: objava poslana
msg-entity-publish-failed = objavljivanje entiteta nije uspjelo: { $e }
msg-kind-publish-failed = objavljivanje vrste nije uspjelo: { $e }
msg-field-publish-sent = entitet { $name }.{ $field }: objava poslana
msg-field-publish-failed = objavljivanje polja nije uspjelo: { $e }
msg-acl-publish-sent = ACL izvođenja: objava poslana
msg-crud-edit-publish-sent = { $path }: objava poslana
msg-acl-publish-failed = objavljivanje ACL izvođenja nije uspjelo: { $e }
msg-yaml-error = greška YAML: { $e }
msg-editor-saved = { $path }:spremi
msg-fetch-review = { $cid } dohvaćeno — pregledajte prije pokretanja
msg-fetch-failed = dohvaćanje { $cid }: { $e }

# ── Glagoli — pristigla pošta ─────────────────────────────────────────────
inbox-empty = pristigla pošta je prazna
inbox-entry-not-found = unos { $n } pristigle pošte nije pronađen
inbox-no-message-id = unos { $n } pristigle pošte nema message_id
inbox-no-verb = nema glagola `{ $verb }` za unos { $n } pristigle pošte
inbox-filter-no-arg = filter zahtijeva argument DID ili alias
inbox-filter-empty = nema poruka od { $did }

# ── Glagoli — izvođenje ───────────────────────────────────────────────────
discover-fetch-failed = otkrivanje nije uspjelo na { $url }: { $e }
discover-json-error = otkrivanje nije uspjelo: nevažeći JSON od { $url }: { $e }
discover-missing-did = otkrivanje nije uspjelo: status.json nedostaje obavezno polje `did`
discover-invalid-did = otkrivanje nije uspjelo: očekivano `did` koje počinje s did:ma:, primljeno `{ $did }`
discover-no-endpoint = upozorenje otkrivanja: `endpoint_id` odsutan u status.json; pohranjen samo DID
discover-hint-endpoint-not-found = Savjet: endpoint not found. Check that 間 exposes /status.json on port 5003.
discover-hint-server-error = Savjet: runtime returned a server error. Check 間 logs and retry.
discover-hint-network = Savjet: network/connectivity issue. Start 間, verify localhost:5003 is reachable, and allow local HTTP access in the browser.
discover-hint-generic = Savjet: verify 間 and IPFS Desktop are running, then retry `.ma`.
discover-success = 間 otkriveno na { $url }
discover-did-line = DID: { $did }
discover-alias-hint =   alias @ma stvoren — pokreni '.my.identity!publish @ma' za objavu svog identiteta.
claim-success = Izvođenje zatraženo za { $did }
claim-conflict = Izvođenje već zatraženo od drugog identiteta
claim-already-owned = Runtime je već zatražen od ove identitete
claim-http-failed = zahtjev nije uspio: HTTP { $status }
claim-error = zahtjev nije uspio: { $e }
claim-no-session = niste prijavljeni; prvo se prijavite za zatražiti izvođenje
runtime-no-verb = nema glagola `{ $verb }` za { $path }

# ── Glagoli — kontrola pristupa ───────────────────────────────────────────
acl-reset = .my.acl resetiran (potpuno otvoren)
err-persist = greška pri spremanju: { $e }
acl-no-verb = nema glagola `{ $verb }` za .my.acl

# ── Glagoli — identitet ───────────────────────────────────────────────────
publish-usage = korištenje: .my.identity!publish <did-ili-pseudonim>
identity-exported = Paket preuzet kao { $filename }
identity-export-failed = Izvoz nije uspio: { $e }

# ── Glagoli — dokumenti ───────────────────────────────────────────────────
doc-content-empty = { $path } je prazno
doc-save-first = { $path } je prazno — prvo spremite
doc-missing-name = nedostaje naziv dokumenta
doc-publish-usage = korištenje: .my.doc.<naziv>!publish <izdavač>
doc-publish-ipld-usage = korištenje: .my.doc.<naziv>!publish-ipld <izdavač>
doc-publish-failed = objavljivanje { $path }: { $e }
doc-publish-ipld-failed = objavljivanje IPLD { $path }: { $e }
doc-publish-error-detail = objava nije uspjela [{ $code }]: { $err }
doc-publish-error-hint = Savjet: { $hint }
doc-publish-hint-session = ponovno se prijavite kako bi operator mogao pristupiti vašim identifikacijskim ključevima
doc-publish-hint-target = use a valid publisher DID or alias that resolves to bare did:ma:<ipns>
doc-publish-hint-network = verify 間 runtime and IPFS are reachable, then retry
doc-publish-hint-resolve = provjerite je li izdavač DID dokument objavljen i sadrži dohvatljivu krajnju točku
doc-publish-hint-acl = ask the publisher operator to allow your DID in ACL
doc-publish-hint-runtime = runtime/plugin odbio je zahtjev; provjerite razlog i pokušajte ponovno nakon popravka entiteta/vremena izvođenja
doc-publish-hint-ipfs = check local Kubo/IPFS health and publisher runtime status
doc-publish-hint-unknown = pregledajte zapisnike vremena izvođenja radi detaljnog uzroka i pokušajte ponovno
doc-store-sent = zahtjev za pohranom poslan ({ $id }) → { $publisher }; CID će stići u odgovoru
doc-ipld-store-sent = zahtjev za pohranom IPLD poslan ({ $id }) → { $publisher }; CID će stići u odgovoru
doc-fetch-done = { $cid } dohvaćeno → { $path } (nije pokrenuto)
doc-fetch-failed = dohvaćanje { $cid }: { $e }
doc-fetch-usage = korištenje: .my.doc.<naziv>!fetch /ipfs/<cid>
doc-cid-value = { $path }.cid = { $cid }
doc-cid-not-set = { $path }.cid nije postavljeno
doc-no-verb = nema glagola `{ $verb }` za { $path }
path-no-verb = nema glagola `{ $verb }` za { $path }

# ── Tekst pomoći — zaglavlja ──────────────────────────────────────────────
help-header-operator = ── naredbe operator ───────────────────────────────────────────────────────────
help-header-messaging = ── poruke ────────────────────────────────────────────────────────────────
help-header-config = ── lokalna gramatika konfiguracije ───────────────────────────────────
help-header-common = ── uobičajene putanje ────────────────────────────────────────────────────
help-header-inbox = ── pristigla pošta ───────────────────────────────────────────────────────
help-header-documents = ── dokumenti ────────────────────────────────────────────────────────────
help-header-i18n = ── jezik ───────────────────────────────────────────────────────────────
help-header-ma = ── 間-space ──────────────────────────────────────────────────────────────
help-header-ma-entry = ── unos 間-razmaka ───────────────────────────────────────────────────────
help-footer = ─────────────────────────────────────────────────────────────────────────

help-cmd-help =   .help                        ovaj tekst
help-cmd-clear =   .clear                       očisti terminal
help-cmd-panic =   .panic                       zadnja mogućnost — koristite ako ste u nevolji
help-cmd-history =   .history [n]                 povijest naredbi (uzastopni duplikati spojeni); neobavezni n prikazuje samo zadnjih n redaka
help-cmd-logout =   .logout                      odjava
help-cmd-batch =   .batch                       evaluiraj privremeni dokument paralelno
help-cmd-batch-sync =   .batch!sync [timeout=60s] / .batch         evaluiraj privremeni dokument red po red

help-msg-echo =   @alias                       prikaži razriješeni DID/DID-URL (poruka se ne šalje)
help-msg-send = @alias!msg body @alias:verb args pošalji poruku akteru
help-msg-fragment =   @alias#fragment:verb body  pošalji na pseudonim s eksplicitnim DID fragmentom
help-msg-escape =   \@name                       doslovni @name (bez pretraživanja pseudonima)


help-config-get =   .path                        dohvati vrijednost lista ili izlistaj podstablo
help-config-filter =   .path [naziv]                izlistaj nazive podključeva koji sadrže naziv
help-config-full =   .path. [naziv]               izlistaj potpune vrijednosti podstabla koje sadrže naziv
help-config-set =   .path: value                 postavi list
help-config-delete =   .path:                       obriši list ili podstablo
help-config-verb =   .path!verb [args]            pokreni lokalni glagol

help-my =   .my                          prikaži cjelokupnu osobnu konfiguraciju
help-aliases =   .my.aliases                  izlistaj pseudonime
help-aliases-set =   .my.aliases.<name>: <did-url>    dodaj/ažuriraj pseudonim (DID ili DID-URL)
help-aliases-del =   .my.aliases.<name>:          ukloni pseudonim
help-runtime-discover =   .ma: claim [port]          otkrij lokalno izvođenje i stvori pseudonim @ma
help-runtime-claim =   .ma: claim [port]             zahtijevaj izvođenje svojim DID-om
help-identity =   .my.identity                 prikaži konfiguraciju identiteta
help-identity-did =   .my.identity.did             prikaži vlastiti DID (samo za čitanje)
help-identity-publish =   .my.identity!publish @pub    objavi vlastiti DID putem usluge izdavača
help-identity-export =   .my.identity!export          preuzmi vlastiti paket identiteta
help-config-path =   .config                      prikaži sve unose .config.*

help-inbox =   .my.inbox                    izlistaj pristiglu poštu (prikaz podstabla)
help-inbox-n =   .my.inbox.N                  prikaži polja unosa N
help-inbox-from =   .my.inbox.N.from             DID pošiljatelja za unos N
help-inbox-reply =   .my.inbox.N!reply [body]     pošalji odgovor (otvori uređivač bez tijela)
help-inbox-open =   .my.inbox.N!open             otvori sadržaj u uređivaču samo za čitanje
help-inbox-del =   .my.inbox.N:                 obriši unos N
help-inbox-delall =   .my.inbox:                   obriši sve unose pristigle pošte
help-inbox-flush =   .my.inbox!flush              ispiši sve unose u terminal
help-inbox-filter =   .my.inbox!filter @who        prikaži samo unose od @who
help-inbox-traverse =   .my.inbox.N.sender.<polje>  lijeno prolazi DID dokumentom pošiljatelja

help-doc-edit =   .my.doc.<naziv>!edit           otvori uređivač sa spremljenim sadržajem
help-doc-edit-cid =   .my.doc.<naziv>!edit /ipfs/<cid>     dohvati CID, otvori za pregled
help-doc-eval =   .my.doc.<naziv>!eval           pokreni spremljeni sadržaj redak po redak
help-doc-publish =   .my.doc.<naziv>!publish @pub   spremi kao sirovi blob (svi tipovi)
help-doc-publish-ipld =   .my.doc.<naziv>!publish-ipld @pub  spremi YAML kao strukturirani DAG-CBOR IPLD čvor
help-doc-fetch =   .my.doc.<naziv>!fetch /ipfs/<cid>    uvezi sadržaj CID (bez pokretanja)
help-doc-cid =   .my.doc.<naziv>!cid            prikaži spremljeni CID
help-doc-del =   .my.doc.<naziv>:              obriši dokument

# ── Help text — language ──────────────────────────────────────────────────
help-i18n-intro = .my.i18n pohranjuje postavke jezika povezane s vašim identitetom.
help-i18n-set = .my.i18n: <code>             choose the language operator uses for this identity
help-i18n-list = .my.i18n!list               popis dostupnih jezičnih kodova

# ── Help text — ma-space ──────────────────────────────────────────────────
help-ma-intro = Soba 間 prostor je između 間 identiteta. ma omogućuje tim identitetima da se pronađu i komuniciraju; kad je tvoj identitet objavljen, možeš sudjelovati.
help-ma-command =   .ma: claim [port] / .ma: did:ma:… / .ma                   poveži se s lokalnim ma runtimeom, pročitaj /status.json i spremi .ma.ctx.*
help-ma-publish =   .my.identity!publish @ma     objavi svoj DID dokument kako bi drugi mogli razriješiti tvoje ključeve i endpoint
help-ma-security = Najjasnija granica povjerenja je tvoj vlastiti 間 runtime s vlastitim IPFS Desktop/Kubo. Udaljeni publisher može biti koristan, ali tada se oslanjaš na tuđu uslugu.
help-ma-links = IPFS Desktop: https://docs.ipfs.tech/install/ipfs-desktop/  間 runtime: https://github.com/bahner/ma-runtime
help-ma-entry-topic =   .help/ma/entry             kako ući u sobu 間

# ── Help text — ma-space entry ────────────────────────────────────────────
help-ma-entry-intro = Kad je tvoj identitet poznat, .enter @ma omogućuje ti ulazak u 間. Pronađi svijet, uđi u njega i sudjeluj odande.
help-ma-entry-steps = Pokreni IPFS Desktop i ma, zatim pokreni .ma. Objavi s .my.identity!publish @ma, pronađi svijet i uđi s .enter @ma.
help-ma-entry-command =   .enter @ma                  uđi u 間 kroz @ma runtime
help-ma-entry-toggle =   .enter                       uključi ili isključi fokus sobe; tvoj identitet ostaje aktivan
help-ma-entry-url =   ?enter=<runtime>             uđi nakon prijave iz dijeljenog URL-a

# ── Verbs — lang ─────────────────────────────────────────────────────────
lang-list-header = Dostupni jezici (postavi s .my.i18n: <code>):
err-lang-not-found = jezik nije pronađen: { $lang }

msg-send-failed = slanje nije uspjelo: { $e }
msg-not-logged-in = nije prijavljen

# ── CBOR / YAML codec errors ──────────────────────────────────────────────
yaml-parse-error = Greška pri parsiranju YAML-a: { $e }
yaml-not-mapping = YAML mora biti mapping (parovi ključ: vrijednost); obični tekst i skalari ne mogu se pohraniti kao DAG-CBOR
dagcbor-encode-error = Greška kodiranja DAG-CBOR: { $e }
cbor-decode-error = Greška dekodiranja CBOR: { $e }
cbor-json-error = Greška pretvorbe CBOR u JSON: { $e }
yaml-serialise-error = Greška serijalizacije YAML-a: { $e }
edit-reply-invalid = Nevažeći odgovor na uređivanje
doc-publish-ipld-error = Objavljivanje IPLD-a nije uspjelo: { $e }

# ── Internal / session errors ─────────────────────────────────────────────
err-inbox-prune-persist = Greška pri pohrani čišćenja pristigle pošte: { $e }
err-config-load = Greška pri učitavanju konfiguracije: { $e }
err-lang-persist = Greška pri pohrani jezika: { $e }
err-history-parse = Greška pri parsiranju povijesti: { $e }
err-history-load = Greška pri učitavanju povijesti: { $e }
err-history-count-invalid = broj povijesti mora biti pozitivan cijeli broj
err-ipfs-reply-decode = Greška dekodiranja IPFS odgovora: { $e }
err-edit-cbor = Greška uređivanja CBOR-a: { $e }
err-popup-blocked = Preglednik je blokirao skočni prozor
status-publishing = objavljujem

# ── redigering ─────────────────────────────────────────────────────
term-error = greška
term-error-detail = greška: { $detail }
msg-new-message = ← [{ $from }] nova poruka — { $count } u pristigloj pošti
msg-chat = { $sender } kaže { $body }

# ── Room events ───────────────────────────────────────────────────────────
room-say   = { $name } kaže { $text }
room-emote = * { $name } { $text }
room-enter = * { $name } ulazi u sobu.
room-leave = * { $name } napušta sobu.
room-drop  = * { $name } ispušta { $thing }.
room-take  = * { $name } podiže { $thing }.
err-edit-decode-failed = uređivanje: pogreška dekodiranja: { $e }
err-edit-fetch-failed = uređivanje: pogreška dohvata: { $e }

# ── Profile management ────────────────────────────────────────────────────
profile-delete-no-session = nema aktivne sesije — profil nije moguće izbrisati
profile-delete-error = brisanje profila nije uspjelo: { $e }
profile-wrong-user = cannot set CID for another profile — only your own
profile-wrong-user-name = cannot set CID for '{ $name }' — only your own profile
profile-no-ma = no 間 runtime configured — run '.ma: claim [port]' first
profile-no-cid = no CID stored for this profile — run '!publish' first
profile-no-cid-in-doc = no profile CID found in DID document — run '!publish' first
profile-publish-sent = profil je šifriran i poslan na IPFS; DID dokument ažurirat će se kad stigne CID
profile-publish-done = profil objavljen — DID dokument ažuriran je s ma.agent CID-om
profile-publish-failed = profile publish failed: { $e }
profile-fetch-done = profile fetched — { $n } keys loaded from IPFS
profile-fetch-failed = profile fetch failed: { $e }
msg-identity-exists = identitet već objavljen — profil ažuriran
profile-import-exists = profile '{ $name }' already exists — delete it first
profile-import-wrong-user = file contains profile '{ $found }', expected '{ $expected }'

# -- CID content operations
cid-op-binary = binarni sadržaj (nije prikazan)
cid-op-cat-truncated = ... (output truncated at { $n } lines)
cid-op-fetch-failed = failed to fetch content: { $e }
cid-op-unknown = unknown content operation: { $op }
cid-op-wc = { $lines } lines  { $words } words  { $chars } chars
profiles-empty = (nijedan)
profiles-deleted = profil { $name } izbrisan
profiles-not-found = profil nije pronađen: { $name }

# -- Help topics index
help-header-topics = -- teme -- upišite .help/<topic> za detalje
help-topic-msg = .help/msg poruke
help-topic-ma = .help/ma                     間-prostor, izdavaštvo i unos
help-topic-path = .help/path                   lokalna gramatika staza točka
help-topic-my =   .help/my                     osobna config
help-topic-inbox =   .help/inbox                  ulazna pošta
help-topic-doc =   .help/doc                    dokumenti
help-topic-actor =   .help/actor                  udaljeni actor
help-topic-z =   .help/z                      javni i privatni Scheme sadržaj
help-topic-zscheme =   .help/zscheme               umetnuti Scheme izrazi i dokumentacija
help-unknown-topic =   .help/{ $topic }: nepoznata tema

# -- Help actor section
help-header-actor = -- udaljeni aktori
help-actor-echo =   @actor                       prikaži razriješeni DID
help-actor-text = @actor[#entity]!msg|!say|!emote body         pošalji izravnu/chat/emotivnu poruku
help-actor-ping = @actor:ping                  živost ping
help-actor-entities =   @actor/entities              ispiši entitete
help-actor-entities-get = @actor/entities/<n>          dobiti čvor entiteta
help-actor-entities-set = @actor/entities/<n>: /ipfs/<cid>   set entity by IPFS reference
help-actor-entities-edit =   @actor/entities/<n>!edit     uredi entitet
help-actor-entities-del = @actor/entities/<n>:         izbrisati entitet
help-actor-config-get =   @actor/config/<key>          dohvati config vrijednost
help-actor-config-set =   @actor/config/<key>: val     postavi config vrijednost
help-actor-acl = @actor/acl                   get ACL
help-actor-acl-edit =   @actor/acl!edit              uredi ACL
help-actor-fragment =   @actor#entity                pošalji pluginu
help-actor-fragment-verb = @actor#entity:verb [args] prema pluginu
help-header-cid-ops = ── Scheme actor calls ───────────────────────────────────────────────────
help-actor-cat = (@actor#entity:verb arg...) call an entity from Scheme and await its reply
help-actor-head = (@actor/path)                fetch remote CRUD content from Scheme
help-actor-tail = (<bafy...>)                  include and evaluate Scheme from an IPFS CID
help-actor-wc = (define x (@actor:verb arg)) zadržati 5 odgovore u okruženju sesije

help-topic-url =   .help/url                    otvaranje operatora putem URL veze
help-topic-i18n = .help/i18n                   preferencija jezika za vaš identitet
help-header-url = ── URL parametri ────────────────────────────────────────────────────────────────
help-url-intro =   Podijeli vezu koja otvara operator s unaprijed ispunjenim primateljem:
help-url-msg =   ?msg=<did>                   unaprijed ispunjava: @<did>!msg (obična poruka)
help-url-say =   ?say=<did>                   unaprijed ispunjava: @<did>!say (glagol say)
help-url-emote =   ?emote=<did>                 unaprijed ispunjava: @<did>!emote (glagol emote)
help-url-ma = ?ma=<did-or-url>              pre-fill runtime DID / HTTP URL
help-url-enter = ?enter=<runtime>             uđite u runtime svijet nakon prijave
help-url-example =   https://ma.bahner.com/?enter=did:ma:k51…
help-url-note =   Unos je unaprijed ispunjen ali nije poslan — pritisni Enter za slanje.
# ── Help text — publishing ────────────────────────────────────────────────
help-topic-publish =   .help/publish                objaviti identitet u mreži
help-header-publish = ── objava identiteta ────────────────────────────────────────────────────────
help-publish-intro = Objavljivanje čini tvoj identitet pronađljivim u mreži. Drugi mogu potražiti tvoj DID da te kontaktiraju.
help-publish-ma = Za objavu trebaš instaliran 間 (lokalno izvršno okruženje). Ono povezuje operator s IPFS/IPNS u tvoje ime.
help-publish-steps = Koraci: pokreni '.ma: claim [port]' za otkrivanje lokalnog ma, zatim '.my.identity!publish @ma'.
help-publish-without = Bez objave drugi te ne mogu doseći — čak i ako znaju tvoj DID, ne mogu razriješiti tvoj endpoint.
profile-fetch-did-resolve-failed = DID not published yet — run '.my.identity!publish @ma' first, then '!publish' your profile
profile-update-done = profile updated — { $n } keys merged from CID
profile-delete-needs-name = navedite naziv profila: .profiles.<name>:

# ── Batch mode ────────────────────────────────────────────────────────────
batch-collecting-started = Prikupljanje serija — naredbe tipa, završavaju s .batch
batch-already-collecting = Već prikupljate seriju — prvo završite s .batch
batch-empty = Serija je bila prazna — ništa za pokretanje
batch-running = Pokrećem batch…
batch-step-timeout = paketni korak je istekao

batch-done = Batch završen za { $secs }s — { $steps } koraka
batch-done-error = Batch završen s pogreškama za { $secs }s — { $steps } koraka
msg-timeout = Poruka je istekla (nema odgovora u 60s)
msg-outbox-open-timeout = akter { $target } je nedostupan — veza je istekla nakon { $ms }ms
msg-outbox-send-timeout = slanje prema { $target } isteklo je nakon { $ms }ms — veza je možda prekinuta
err-unknown-command = nepoznata naredba: { $path }
err-read-only-path = { $path } je samo za čitanje
help-cmd-batch-async =   .batch!async [timeout=60s] / .batch        evaluiraj privremeni dokument paralelno


# ── Gossip broadcast ──────────────────────────────────────────────────────

# ── Scheme ────────────────────────────────────────────────────────────────
scheme-cid-fetch-error = Dohvaćanje CID-a { $cid } nije uspjelo: { $reason }
scheme-include-error = include: { $reason }
scheme-not-a-cid = Nevažeći CID: { $value }
label-runtime = 間
label-runtime-placeholder = did:ma:...
warning-remote-runtime = Upozorenje: Vaš privatni IPNS ključ bit će poslan ovom izvršnom okruženju radi objave identiteta. Koristite samo izvršno okruženje kojemu u potpunosti vjerujete.

# -- Help text -- z and my
help-header-z = ── .z i .my ─────────────────────────────────────────────────────────────────
help-z-public =   .z.*                       javni ili sadržaj koji se može objaviti; nemojte spremati tajne ovdje
help-z-scheme =   .z.scheme                  Scheme skripta koja se učitava i evaluira pri pokretanju
help-z-control =   .z.scheme                 sami kontrolirate sadržaj skripte za pokretanje
help-z-private =   .my.*                     privatna lokalna konfiguracija; Scheme se može spremati i ovdje
help-z-choice =   .z.* / .my.*               koristite .z.* za javni Scheme i .my.* za privatni Scheme

# -- Help text -- zscheme
help-header-zscheme-topic = ── zscheme ──────────────────────────────────────────────────────────────
help-zscheme-intro = zscheme vrednuje Scheme izraze ugrađene u operator naredbe i umeće rezultat u redak prije slanja.
help-zscheme-inline =   > say 7 + 5 = (+ 7 5)    umetnuti primjer; šalje "say 7 + 5 = 12"
help-zscheme-define =   (define x 12)             definicije ostaju tijekom trenutne prijavne sesije
help-zscheme-doc = Dokumentacija: https://github.com/bahner/rust-ma-zscheme


help-aliases-qr =   .my.aliases.<name>!qr         open camera QR input and set alias/value

passphrase-placeholder = This password is your only defense against the Dark Arts!
error-passphrase-too-short = passphrase must be at least 20 characters
profile-empty-z-warning = Upozorenje: .z je prazan — vaš profil ne može raditi bez zscheme izvora. Pogledajte https://github.com/bahner/zscheme
