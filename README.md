# RJavascript

![Rust](https://img.shields.io/badge/Rust-000000?logo=rust&logoColor=white)
![JavaScript](https://img.shields.io/badge/JavaScript-F7DF1E?logo=javascript&logoColor=black)
![deno_core](https://img.shields.io/badge/deno__core-000000?logo=deno&logoColor=white)
![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)

**RJavascript** est une bibliothèque Rust développée spécifiquement pour [RSource](https://github.com/Antidino72/RSource). Elle fournit une couche d'abstraction permettant de gérer l'intégration d'un runtime JavaScript dans un projet Rust.

Son objectif est de centraliser les problématiques liées à l'exécution de JavaScript, de sécuriser les interactions entre Rust et JavaScript et de proposer une interface indépendante du runtime utilisé.

RJavascript ne contient pas de logique métier ou de fonctionnalités propres au moteur RSource. Il s'agit d'une bibliothèque d'infrastructure destinée à être utilisée par celui-ci.

## Fonctionnalités

| Fonctionnalité | Description |
|---|---|
| **Sécurité des chemins** | Contrôle et validation des chemins d'accès, prévention des attaques par traversée de répertoires (*Path Traversal*) et restriction des accès aux ressources autorisées. |
| **Sécurisation des interactions** | Encadrement des échanges entre Rust et JavaScript, validation des données et contrôle des opérations accessibles. |
| **Abstraction du runtime** | Fourniture d'une interface indépendante du runtime JavaScript afin de ne pas exposer ses spécificités à RSource. |
| **API structurée** | Organisation des fonctionnalités exposées en JavaScript selon une hiérarchie de modules, sous-modules et fonctions, plutôt que des opérations isolées. |
| **Génération TypeScript** | Génération automatique des déclarations `.d.ts` correspondant à l'API JavaScript pour bénéficier du typage et de l'autocomplétion. |
| **Gestion de l'exécution** | Centralisation de l'exécution et de la gestion des environnements JavaScript depuis Rust. |

## Runtime

RJavascript utilise actuellement [`deno_core`](https://github.com/denoland/deno_core) comme runtime JavaScript.

Son architecture vise toutefois à isoler cette dépendance afin de permettre une éventuelle migration vers un autre runtime sans nécessiter de modifications majeures dans RSource.

## Relation avec RSource

RJavascript est conçu comme une dépendance technique de RSource.

Il reste indépendant des systèmes propres au moteur : aucune logique de gameplay, de rendu, de gestion des entités ou de chargement des cartes n'a vocation à être implémentée dans RJavascript.

Son périmètre se limite à l'infrastructure nécessaire pour intégrer, exécuter, sécuriser et gérer les interactions avec JavaScript.

**Projet associé :** [RSource](https://github.com/Antidino72/RSource)

## Licence

[MIT](LICENSE).