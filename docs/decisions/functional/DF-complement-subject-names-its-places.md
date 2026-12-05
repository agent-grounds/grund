# DF-complement-subject-names-its-places: The complement's Citation directions bullet names its places once the Project map lists them

**Date:** 2026-12-05

Settles how the managed block names the complement `code` in its Citation directions bullet once the complement lists places, as [§FS-init.2.3.5](../../functional-spec/FS-init.md#235-citation-directions) specifies, how `grund config migrate` compares that bullet ([§FS-config-migrate.5.3](../../functional-spec/FS-config-migrate.md#53-guidance)), and why the change moves the block's version ([§FS-init.2.3.7](../../functional-spec/FS-init.md#237-the-block-version)). Serves [§GOAL-agent-grounding](../../goals.md#goal-agent-grounding-agents-stay-cited-as-they-work): the block an agent reads at the start of a session must not contradict itself about which rule governs a file. Reported as [grund#1502](https://github.com/agent-grounds/grund/issues/1502).

## status: Accepted

## 1. Context

Once the complement lists places, the Project map gives it a row ([§FS-init.2.3.4](../../functional-spec/FS-init.md#234-managed-block-content-sections), [§FS-config-v2.schema.places.complement](../../functional-spec/FS-config-v2.md#schemaplacescomplement-code-is-the-complement-by-name)). Its bullet still read `Each source file outside the Project map (**code**) that cites anything`, the subject [§FS-init.2.3.5](../../functional-spec/FS-init.md#235-citation-directions) and [§DF-directions-render.2.2](DF-directions-render.md#22-the-rules-the-render-follows) gave the complement whatever the map called its row. So one block listed `src/` in the map and then put the files of `src/` outside it. grund's own block read that way, and so did the block of every version-1 config with `[scan] include` once migrated, because migration turns the include into the complement's places. A title for the row changed only the parenthetical, so the same title appeared in the map row and again in the sentence that put that row's files outside the map.

The subject had been kept still on purpose. The guidance gate refuses any difference in `### Citation directions` ([§FS-config-migrate.5.3](../../functional-spec/FS-config-migrate.md#53-guidance)), and a version-1 file cannot list complement places. Moving the subject with the places would have made migration refuse exactly the configs that gain them.

## 2. Decision

### 2.1 One form for every place shape

Once the complement lists places, its subject names them the way a non-citable row's does, from the labels the map row prints: `Each source file in **build.gradle, src/** that cites anything`. The labels are in place order, in one bold span joined by `, `, a folder with a trailing `/` and a file bare. Folders, files and a mix all take this one form. It keeps *source file*, because the code rule judges no Markdown file ([§FS-check.3.11](../../functional-spec/FS-check.md#311-missing-required-citation)), and complements do list Markdown files: grund's own lists `AGENTS.md`. It keeps *that cites anything*, which carries the meaning ([§DF-directions-render.2.3](DF-directions-render.md#23-two-lines-the-ticket-settled-and-why-they-differ)). With no places the complement's extent is the config root and the map has no row for it, so `outside the Project map (**code**)`, with its title where it has one, is true there and stays.

### 2.2 A place that holds another row's place

grund's complement lists `docs/`, which holds `docs/functional-spec/`, and a migrated `[scan] include = ["docs"]` holds every home under it. Those files belong to the deeper row ([§FS-config-v2.schema.places.ownership](../../functional-spec/FS-config-v2.md#schemaplacesownership-a-listed-file-then-the-deepest-folder)), so `Each source file in **docs/**` would claim them. Where any of the complement's places holds a place of another row, the subject adds `that no other row claims and`, the map row's own words: `Each source file in **docs/, src/** that no other row claims and that cites anything`. "Holds" is the test file ownership uses: a folder holds what lies under it, and a file holds only itself.

### 2.3 The title drops out once places exist

A non-citable row's subject never carries the row's title, and the map row just above the bullet prints it. So a titled complement with places reads exactly like an untitled one. Without places the title still says what the complement covers, as before.

### 2.4 The migration gate compares in the candidate's spelling

The guidance gate spells the complement's subject from the candidate's places on both sides, as it already spells a grounding setting in the candidate's grammar ([§FS-config-migrate.5.3](../../functional-spec/FS-config-migrate.md#53-guidance)). The subject is the only thing set aside. A complement rule on one side only, or a different obligation, is still refused, so migration refuses nothing it accepted before. The report gate drops the matching stale finding on the root block's directions, as it does for the setting ([§FS-config-migrate.5.2](../../functional-spec/FS-config-migrate.md#52-the-report-gate)).

### 2.5 The migrate note gains a clause at its end

When the candidate declares a citation rule for the complement, migrate's Project-map note goes on to say that the next `grund init` names those places in the code bullet. The clause follows the note's last word, so the text 0.23.0 printed stays whole as a prefix ([§FS-errors.requirements.prefix-windows](../../functional-spec/FS-errors.md#requirementsprefix-windows-a-wording-change-keeps-the-old-message-whole-until-its-window-closes)). Without such a rule the block has no bullet for the clause to name, and the note is unchanged.

### 2.6 What it costs

The bullet's words change for a given config, so the block's version moves ([§FS-init.2.3.7](../../functional-spec/FS-init.md#237-the-block-version)): v47–v50 become v51–v54. Changes that land between two releases share one bump. A change to the same bullet for a complement closed to every citation (grund#1456) therefore shares these versions if it lands before the next release, and the two compose: `Each source file in **src/, tests/** must not cite anything.`

## 3. Consequences

- The map row and the bullet are read from one list of places, so the block stops contradicting itself ([§AR-system.principle](../../architecture/README.md#principle-one-fact-one-point-one-implementation)).
- Every block an earlier release wrote is reported outdated until `grund init` re-renders it. No verdict over a repository's own files moves.
- A script that greps for `outside the Project map` stops matching where the complement lists places.

## 4. Alternatives considered

| Option | Why rejected |
|---|---|
| `Each source file in **src/** or **tests/**`, the issue's wording and the one the version-2 proposal planned ([§DISC-core-concerns](../../discussions/proposals/2026-09-30-core-concerns.md#disc-core-concerns-three-concerns-over-two-trees--how-the-configuration-the-core-spec-and-the-engine-are-organized)) | The non-citable subject shipped as one bold list, `**tests/e2e/, tests/integration/**`. A second joining style would give the block two ways to name a set of places. |
| The non-citable row's file forms, `Each of the files **…**` and `The file **…**` | They drop *source*, and so state a rule over Markdown files that the code rule never judges ([§FS-check.3.11](../../functional-spec/FS-check.md#311-missing-required-citation)). |
| Refuse the migration when the subject moves | It refuses exactly the version-1 configs with `[scan] include`, the ones the report is about, with `repair: none`. |
| Keep `outside the Project map` and drop the complement's map row | The row is specified ([§FS-config-v2.schema.places.complement](../../functional-spec/FS-config-v2.md#schemaplacescomplement-code-is-the-complement-by-name)) and tells an agent where the complement's files are. The sentence was the false part. |

## release-note: Release note

- [§FS-init.2.3.5](../../functional-spec/FS-init.md#235-citation-directions): **The complement's Citation directions bullet names its places once the Project map lists them.** Where `[schema.kinds.code]` lists places, as every version-1 config with `[scan] include` does once migrated, the `grund init` block now reads `Each source file in **src/, tests/** that cites anything should cite FS or AR.` instead of `Each source file outside the Project map (**code**) that cites anything …`. It adds `that no other row claims and` where a place holds another row's home, and leaves out the row's title. A complement with no places keeps the old bullet. `grund config migrate --to 2` accepts the same configs as before, and its Project-map note gains a clause naming the bullet. The block moves from v47/v48 and v49/v50 to **v51/v52** and **v53/v54**, so `grund check` reports a block an earlier release wrote as outdated. **What an upgrader does:** run `grund init` once to re-render the block; unmanaged content is kept. (agent-grounds/grund#1502)
