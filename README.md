<div align="center">

# POC — Architecture hexagonale avec Laravel for Rust

*Un domaine métier qui compile sans le framework, dans une application Laravel for Rust*

[![CI](https://img.shields.io/github/actions/workflow/status/xPiston/poc-hexa-laravel-rust/ci.yml?style=flat-square&label=CI)](https://github.com/xPiston/poc-hexa-laravel-rust/actions)
![Rust](https://img.shields.io/badge/Rust->=1.99-dea584?style=flat-square&logo=rust&logoColor=white)
![PostgreSQL](https://img.shields.io/badge/PostgreSQL-16-4169e1?style=flat-square&logo=postgresql&logoColor=white)
![Inertia](https://img.shields.io/badge/Inertia-React%2019-9553e9?style=flat-square)
![Node.js](https://img.shields.io/badge/Node.js->=22.18-3c873a?style=flat-square&logo=nodedotjs&logoColor=white)

[Pourquoi ce POC](#pourquoi-ce-poc) • [Stack](#stack) • [Lancer la démo](#lancer-la-démo) • [Tests](#tests) • [Organisation](#organisation)

</div>

Même projet que [la version Symfony](https://github.com/xPiston/poc-hexa-symfony), [la version
Quarkus](https://github.com/xPiston/poc-hexa-quarkus), [la version Go](https://github.com/xPiston/poc-hexa-go) et [la version
Adonis](https://github.com/xPiston/poc-hexa-adonis) — elles-mêmes portées depuis une [version
Laravel](https://github.com/xPiston/poc-hexa-laravel) — mais sur [Laravel for
Rust](https://laravel.com/rust), sorti en bêta le 1ᵉʳ décembre 2026.

Le domaine et les use cases portent exactement les mêmes règles métier que les
autres versions — machine à états, disponibilité, liste d'attente, pénalité
d'annulation, expiration des demandes non confirmées — et le front affiche
exactement la même interface.

## Pourquoi ce POC

**L'hexagone est fait de crates.** `crates/booking-domain` et
`crates/booking-application` ne dépendent pas de `laravel-rust`. Ce n'est pas une
convention qu'un outil vérifie après coup : la version Symfony a besoin de
`deptrac`, la version Adonis de `dependency-cruiser`, et ici il n'y a rien à
configurer, parce que le domaine n'a pas la dépendance. Écrire `use laravel::...`
dans `crates/booking-domain` ne compile pas.

```console
$ cargo tree -p booking-domain --depth 1
booking-domain v0.1.0
├── async-trait
├── jiff
├── thiserror
└── uuid
```

Quatre dépendances, et aucune n'est un framework : des dates (Rust n'a pas de
type calendaire dans sa bibliothèque standard), des UUID, une dérive d'erreur, et
de quoi écrire un trait `async` appelable à travers un `dyn`.

**Le front passe par [Inertia](https://inertiajs.com) et non par une SPA
découplée.** Les quatre autres versions servent une API REST en JSON à un client
React qui gère son propre routage et garde un jeton dans le `localStorage`. Ici
les pages React sont rendues par les mêmes routes que l'application, avec leurs
props : plus d'API à exposer, plus de jeton à stocker, plus de client HTTP.
L'interface est identique au pixel — mêmes composants, mêmes couleurs, même grille.

> [!TIP]
> Le test qui résume le POC : `booking:create` crée une réservation sans qu'une
> ligne de code HTTP soit chargée, et `booking:expire-pending` fait tourner un use
> case que l'interface n'expose pas du tout. Supprimez tout `src/http` et les deux
> commandes console continuent de fonctionner.

## Stack

| Composant | Version / choix |
| --- | --- |
| Langage | Rust 1.99+ (édition 2024) |
| Framework | [Laravel for Rust](https://laravel.com/rust) 0.1 (bêta) |
| Base | PostgreSQL 16 (18 en CI) |
| Front | Inertia v3 + React 19 + TypeScript + Tailwind 4 via Vite Plus |
| Console | [clap](https://docs.rs/clap) |
| Tests | `cargo test --workspace` + `#[laravel::test]` |
| Déploiement | Docker Compose |

## Lancer la démo

```bash
docker compose up --build
```

| Service | URL |
| --- | --- |
| Application | http://localhost:8093 |
| PostgreSQL | `localhost:5438` |

Comptes de démo (mot de passe `password`) : `alice@booking.test`,
`bob@booking.test`, `carol@booking.test`.

Les migrations et le seed de démo tournent au démarrage du conteneur `app`. Le
conteneur `scheduler` réutilise le même binaire pour `schedule:work`, qui
déclenche `booking:expire-pending` toutes les cinq minutes.

La première construction prend plusieurs minutes : Laravel for Rust compile
l'application en un binaire, là où PHP n'a rien à compiler. En échange, l'image
finale n'embarque ni php-fpm ni JVM.

> [!NOTE]
> Aucune clé d'application n'est versionnée : le conteneur en génère une au
> démarrage si vous n'en fournissez pas. Posez `APP_KEY` dans un `.env` (ignoré
> par Git, lu automatiquement par Compose) pour que les sessions survivent à un
> redémarrage.

### Ce qu'il faut regarder dans la démo

1. Connectez-vous avec Alice et ouvrez le planning de la **Salle Everest** :
   demain, de 11 h à 12 h, est occupé.
2. Cliquez dessus. La ressource est complète, donc l'application ne montre pas
   une erreur : elle propose la **liste d'attente**.
3. Déconnectez-vous, reconnectez-vous avec Bob. Il est déjà en liste d'attente
   sur ce créneau (c'est le seed).
4. Revenez sur Alice et annulez sa réservation de 11 h depuis « Mes
   réservations » : elle est à moins de 24 h, donc **annulée avec pénalité**, et
   Bob est **promu et notifié** dans la même requête. La notification part dans
   les journaux (voir plus bas).

## Développement local

```bash
cp .env.example .env
cargo run -- key:generate

docker compose up -d db          # ou votre propre PostgreSQL
cargo run -- migrate
cargo run -- db:seed

npm install
npm run dev                      # serveur, planificateur et Vite ensemble
```

L'application répond alors sur http://localhost:8000.

### Configuration

Les variables utiles de `.env` (toutes documentées dans `.env.example`) :

| Variable | Défaut | Rôle |
| --- | --- | --- |
| `APP_KEY` | générée au démarrage | Chiffrement des sessions ; à fixer pour les conserver entre deux redémarrages |
| `DATABASE_URL` | `postgres://app:secret@127.0.0.1:5438/app` | Connexion PostgreSQL |
| `MAIL_MAILER` | `log` | Pas de SMTP dans Laravel for Rust ; passer à `resend` pour un vrai envoi |
| `SESSION_DRIVER` | `database` | Sessions persistées en base |
| `INERTIA_SSR` | `false` | Active le rendu serveur Inertia |

## Tests

```bash
cargo test --workspace
```

**`--workspace` est important** : le domaine et les use cases sont des crates à
part, et un `cargo test` nu ne testerait que la coquille. 100 tests, en trois
niveaux :

| Niveau | Où | Combien | Ce qu'il touche |
| --- | --- | --- | --- |
| Domaine | `crates/booking-domain` | 43 | Rien. Pas de base, pas de runtime async. |
| Use cases | `crates/booking-application` | 24 | Quatre doubles en mémoire et une horloge figée. |
| Acceptation | `tests/` | 33 | L'application entière, sur une vraie base PostgreSQL. |

Les deux premiers niveaux tournent en **moins d'un centième de seconde** parce
qu'ils ne branchent rien : c'est le bénéfice concret de l'hexagone, et c'est
aussi ce qui rend les règles métier agréables à faire évoluer.

Les tests d'acceptation ont besoin d'un PostgreSQL accessible par
`DATABASE_URL`. `refresh_database` donne à chaque test sa propre copie de la base
et annule ses écritures à la fin, donc ils tournent en parallèle sans se gêner.

Côté front :

```bash
npm run types:check
npm run check
```

Le rendu côté serveur fonctionne aussi, et c'est un moyen commode de vérifier
l'interface sans navigateur : `npm run build:ssr`, puis lancer le bundle avec
`npm run ssr` à côté du binaire avec `INERTIA_SSR=true`. Les trois pages rendent
alors leur HTML complet, grille du planning comprise.

## Organisation

```text
crates/
  booking-domain/        metier pur : entites, value objects, services de
                         domaine, erreurs, PORTS SORTANTS. Aucun framework.
  booking-application/   use cases, PORTS ENTRANTS, et les doubles en memoire
                         des ports. Ne depend que du domaine.
src/
  app.rs                 LA COMPOSITION ROOT : le seul fichier qui sait quelle
                         implementation est derriere quel port.
  http/                  adapter entrant HTTP : handlers Inertia, presenter,
                         traduction des erreurs metier en reponses.
  console/               adapter entrant console : booking:create,
                         booking:expire-pending, et le planificateur.
  infrastructure/        adapters sortants : depots PostgreSQL, horloge,
                         notificateur, et le mapper ligne <-> agregat.
  models/                les modeles Laravel. Ce sont des LIGNES, pas le
                         domaine : d'ou le suffixe Record.
database/
  migrations/            le schema, identique a celui des autres versions.
  seeders/               les donnees de demo, creees VIA LE DOMAINE.
resources/js/            les pages Inertia, les composants et le layout.
tests/                   les tests d'acceptation.
```

### Les ports

Quatre ports **sortants**, déclarés par le domaine dans son vocabulaire :
`BookingRepository`, `ResourceRepository`, `Clock`, `Notifier`.

Cinq ports **entrants**, un par use case : `CreateBooking`, `ConfirmBooking`,
`CancelBooking`, `PromoteFromWaitlist`, `ExpirePendingBookings`.

Les handlers HTTP et les commandes console reçoivent les ports entrants par
`Inject<dyn CreateBooking>` dans leur signature, jamais le handler concret.
C'est l'injection par interface du `config/services.yaml` de Symfony, sans
fichier de configuration : le branchement tient dans `src/app.rs`.

**Deux adapters entrants, un seul cœur.** `booking:create` crée une réservation
sans qu'une ligne de code HTTP soit chargée, et `booking:expire-pending` fait
tourner un use case que l'interface n'expose pas du tout. Supprimer tout
`src/http` laisserait les deux commandes fonctionnelles.

## Ce que Rust change, concrètement

Trois endroits où le compilateur fait le travail qu'un outil ou une revue de code
faisait dans les autres versions.

**Les erreurs métier sont exhaustives.** Les versions Go et Symfony ont un type
par règle violée, et leur adapter HTTP fait un `switch` sur le type concret avec
une branche par défaut. Ici `DomainError` est une énumération, donc le `match` de
`src/http/domain_errors.rs` ne compile pas si on ajoute une règle sans décider de
son code HTTP et de la phrase que l'utilisateur lira. Il est impossible d'oublier
d'exposer une nouvelle règle.

**L'agrégat ne peut pas être contourné.** Les champs de `Booking` sont privés au
module. En Go et en PHP c'est une convention que rien ne vérifie ; ici un adapter
qui tenterait d'assigner `status` directement ne compile pas, et la seule façon de
changer d'état reste `transition_to`, qui consulte la machine à états.

**La grille du planning est calculée une seule fois.** Dans la version
React/REST, le chevauchement entre une réservation et une case horaire était
réimplémenté en TypeScript, à côté de la règle du domaine. Avec Inertia c'est
`TimeSlot::overlaps` qui répond, côté serveur : il n'y a plus deux conventions
d'intervalle à garder d'accord.

## Ce qui diffère des autres versions, et pourquoi

**Pas de Mailpit.** Laravel for Rust ne fournit pas de transport SMTP. Le mailer
`log` écrit chaque notification dans les journaux, où elle est parfaitement
lisible :

```text
laravel::mail: Mail logged to="bob@booking.test"
  subject="Bonne nouvelle : votre reservation est confirmee"
  text="Une place s'est liberee : votre reservation du 02/12/2026 a 11:00 (UTC) est confirmee."
```

En échange, le notificateur fait quelque chose que la version Go ne fait pas : le
domaine ne transporte qu'un `AttendeeId` opaque, et l'adapter **retrouve le
compte derrière cet identifiant** pour écrire à la bonne adresse, au lieu de
fabriquer une adresse de démonstration.

**Pas de conteneur `frontend`, pas d'API REST.** C'est Inertia. La route
`/api/version` reste pour la supervision.

**Les ports entrants vivent dans la couche application** et non dans le domaine,
contrairement aux versions Go et Symfony. La raison est le typage : la signature
d'un port entrant nomme son type d'erreur, et « réservation introuvable »
appartient à l'orchestration, pas au métier. En Go (`error`) et en PHP (exceptions
non déclarées dans la signature) la question ne se pose pas.

**Les doubles en mémoire des ports vivent aussi dans la couche application**,
alors que les autres versions les rangent dans l'infrastructure. Une dépendance de
test de `application` vers `app` serait un cycle de crates : c'est le compilateur
qui impose ce choix, pas un avis.

**Une réservation ne peut plus être touchée que par son propriétaire.** Les
versions Go, Symfony et Quarkus laissent n'importe quel compte connecté confirmer
ou annuler la réservation d'un autre en connaissant son identifiant. C'est un
trou, il est bouché ici (`assert_mine`), et la réponse est 404 et non 403 : un
identifiant qui n'est pas le vôtre ne doit même pas confirmer qu'il existe.

**Tout est en UTC, et l'interface le dit.** Le domaine, la base et le planning
travaillent dans le même fuseau ; une réservation de 9 h est à 9 h pour tout le
monde. Les autres versions calculaient la grille dans le fuseau du navigateur.

**Le catalogue de ressources est trié par nom.** Il l'était par ordre
d'insertion dans la version Go, ce qui n'est pas déterministe ; en revanche le
planning s'ouvre donc sur « Espace Coworking », qui n'a pas de réservation de
démo. Choisissez « Salle Everest » dans la liste.

## Remarques sur la bêta

> [!WARNING]
> Laravel for Rust est en bêta : les versions avant la 1.0 peuvent casser des
> API.

Trois choses rencontrées en écrivant ce POC, qui valent d'être sues :

- la documentation complète est **livrée dans le dépôt du framework**
  (`docs/*.md`) et non dans le crate publié, donc le script
  `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` du squelette
  ne trouve rien ;
- `laravel::resolve` renvoie un `Inject<T>`, alors que `app.resolve` sur le
  conteneur renvoie un `Arc<T>` ;
- une construction à froid est longue (quelques minutes), ce qui change la boucle
  de développement par rapport à PHP. `npm run dev` recompile en tâche de fond à
  chaque changement de `src/` ou de `crates/`.
