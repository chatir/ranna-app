# RANNA — application Desktop + tablette Android

Le design RANNA (Space) devient une vraie application, pas un site :
même interface, moteur de sonnerie intégré (Rust), hors-ligne.

## Ce qui est dedans
- `dist/` — interface RANNA complète (copie du Space) + voix Cléo/Zali,
  hymne national (voix + instrumental), images. `ranna-bridge.js`
  relie l'interface au moteur natif (inactif dans un navigateur).
- `src-tauri/` — Tauri 2. Moteur intégré (`src/lib.rs`) : fuseau
  Africa/Casablanca, programmes Normal/Vendredi/Ramadan/Examens/
  Week-end/Vacances, hymne 07:55 lundi + dernier jour, sonnerie
  manquée journalisée et JAMAIS sonnée en retard (grâce 90 s),
  anti-doublon, démarrage automatique (desktop), instance unique.
  Le programme est synchronisé depuis l'interface et persisté.
- `.github/workflows/` — builds gratuits sur GitHub Actions :
  macOS `.dmg` (universel Intel+Apple Silicon), Windows `.msi` + `.exe`,
  Android `.apk` (tablette, debug-signé, installable directement).

## Construire
1. Pousser ce dossier sur GitHub (repo privé ou public).
2. Onglet **Actions** → lancer « Build RANNA desktop » et
   « Build RANNA Android APK » (ou pousser un tag `v0.1.0`).
3. Télécharger les artefacts : dmg / msi / exe / apk.

En local : `npm install && npm run dev` (nécessite Rust + dépendances
Tauri de l'OS). Test web sans compilation : `npm run test:web`.

## Limites honnêtes
- Non compilé ici (VM Linux sans SDK Mac/Windows/Android) : la
  compilation se fait sur GitHub Actions, à valider au premier run.
- macOS : app non signée/notarisée (compte Apple payant) → premier
  lancement : clic droit → Ouvrir. Windows : SmartScreen → Informations
  complémentaires → Exécuter quand même. APK debug-signé : autoriser
  l'installation depuis cette source sur la tablette.
- L'appareil doit rester allumé (PC/Box/tablette branchée) pour sonner ;
  sur Android, désactiver l'optimisation batterie pour RANNA.
- iOS non inclus (compte Apple Developer payant requis).

Logo RANNA (cloche dans le R, ondes dorées) : en-tête de l'application et icônes Mac/Windows/Android.
