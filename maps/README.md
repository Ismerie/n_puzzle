# Maps de test

- `valid/` : maps bien formées, que le parseur doit accepter.
  `unsolvable_*` sont valides côté format mais **insolubles** : le parseur les accepte,
  c'est le solveur (test de parité) qui devra dire « insoluble ».
- `error/` : une seule erreur par fichier, la première ligne `# ERREUR attendue : ...` dit laquelle.

Tester tout d'un coup :

```sh
cargo build -q 2>/dev/null; for f in maps/valid/* maps/error/*; do echo "== $f"; ./target/debug/src "$f" astar manhattan 2>&1 | head -1; done
```
