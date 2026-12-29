# References

For agents and contributors: what to consult, and for what. External corpora are
public-domain primary sources for ground-truthing Sitchin's retelling and for the
rights-clean rebuild path (see `source-map.md`, rights boundary).

## External corpora

| Resource | Where | Use |
|---|---|---|
| AMGG — Ancient Mesopotamian Gods and Goddesses | https://oracc.museum.upenn.edu/amgg | Canonical attributes and iconography of Enki/Ea, Enlil, Anu, Ninmah/Ninharsag, Marduk. First stop for any deity depiction. |
| ORACC project list | https://oracc.museum.upenn.edu/projectlist.html | Corpus hub: ePSD2 (Sumerian dictionary), DCCLT (lexical texts), OGSL (sign list), CDLI (tablet archive). |
| ETCSL — Electronic Text Corpus of Sumerian Literature | https://etcsl.orinst.ox.ac.uk/ | Sumerian narrative poems: Enki and Ninharsag, Enki's journeys, the Sumerian flood story, city laments. Not on ORACC — Oxford hosts it. |
| eBL — Electronic Babylonian Library | https://www.ebl.lmu.de/ | Akkadian narratives: Atrahasis, Enūma Eliš, Gilgameš. Munich hosts it. |

## In-repo canon (binding design documents)

- `screenplay/art/characters/enki.md` — Enki character-sheet standard, including the
  source-text appearance canon (what the literature says Anunnaki look like).
- `screenplay/art/background/nibiru-cultural-traditional-art.md` — Nibiru material
  culture and ritual grammar (treaty restraint, mourning, seals).
- `screenplay/development/characters.md` — cast guide: desire/fear/contradiction per
  character.
- `screenplay/development/continuity.md` — continuity locks across the saga.
- `screenplay/development/source-map.md` — tablet-to-film mapping and compression
  rules; also holds the external corpora list.
- `screenplay/README.md` — saga architecture, targets, story rules (authoritative).

## Citation convention

The book text lives in page files at the repo root: `{intro|tabletN|glossary}_p{global_page}.txt`.
Cite pages as `tablet6_p108`, not by book page number. Key appearance citations:

- `tablet9_p150` — "in our image and in our likeness… he is we" (one humanlike species).
- `tablet9_p149` — Enki "bearded, tired, and old" (beards mark mature males).
- `tablet12_p203` — Anu's sons "old and bearded"; Anu/Antu aged; Ninharsag "bent and wrinkled."
- `tablet6_p108` — Ti-Amat: smooth skin and sand-hued hair as the Anunnaki benchmark.
- `tablet6_p101` — failed Adamu "shaggy with hair all over" (hairiness = failure mode).
- `tablet9_p156` — Ziusudra: snow-white skin, wool hair, sky eyes (divine-paternity omen).
- `tablet1_p11`, `tablet12_p201` — the "black-headed people" (human baseline).
- `tablet4_p71` — Anu takes "the tallest seat" (stature ordering).
- `tablet3_p49`, `tablet2_p41`, `tablet8_p133` — Eagle helmets, Fish suits, Testers: gear, not anatomy, signals otherness.
- `tablet14_p236` — Galzu's identity deliberately unresolved.

## Image-generation workflow

- Generate in the Kimi iOS app from the paste-ready cards in
  `screenplay/art/images/batch-5-prompts.md` — filename and aspect ratio per card;
  every Anunnaki-bearing prompt restates the humanlike-morphology lock.
- The canonical index with artifact IDs is `screenplay/art/images/images.md`; promote
  finished images there and update the totals.
- Binaries are tracked in git: one commit per image, filename as the commit subject,
  pushed individually.
- Drift audits: check generated images against the canon above; the audit table in
  `batch-5-prompts.md` records past deviations (grey-alien morphology) and their fixes.
