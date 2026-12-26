use sea_orm_migration::{
	prelude::*,
	sea_orm::{DbBackend, Statement}
};

#[derive(DeriveMigrationName)]
pub struct Migration;

/// The seeded projects' slug, old name and new name. Slugs stay: code and links
/// use them.
const PROJECTS: &[(&str, &str, &str)] = &[
	(
		"oneclient-launcher",
		"OneClient launcher",
		"Vexmine Client launcher"
	),
	("polyplus", "PolyPlus", "VexminePlus"),
	(
		"polyplus-services",
		"PolyPlus services",
		"VexminePlus services"
	),
	(
		"oneclient-bundles",
		"OneClient bundles",
		"Vexmine Client bundles"
	)
];

const RENAME_PROJECT: &str =
	"UPDATE support_projects SET name = $3 WHERE slug = $1 AND name = $2";

/// VexminePlus's mod ID, next to PolyPlus's so older logs still match
const ADD_MOD_ID: &str = "UPDATE support_projects SET mod_ids = array_append(mod_ids, \
                          'vexmineplus') WHERE slug = 'polyplus' AND 'polyplus' = \
                          ANY(mod_ids) AND NOT EXISTS (SELECT 1 FROM support_projects p \
                          WHERE 'vexmineplus' = ANY(p.mod_ids))";

const REMOVE_MOD_ID: &str = "UPDATE support_projects SET mod_ids = array_remove(mod_ids, \
                             'vexmineplus') WHERE slug = 'polyplus'";

struct MacroText {
	old_name: &'static str,
	name: &'static str,
	old_body: &'static str,
	body: &'static str
}

/// The seeded macros that name the old mod or launcher, as they were seeded
const MACROS: &[MacroText] = &[
	MacroText {
		old_name: "Smart App Control blocks PolyPlus",
		name: "Smart App Control blocks VexminePlus",
		old_body: "Windows Smart App Control is blocking PolyPlus. To turn it off, open \
		           Windows Security, go to App & browser control, then Smart App Control \
		           settings. Windows won't let you turn it back on without resetting \
		           your PC, so only do this if you're fine with that.",
		body: "Windows Smart App Control is blocking VexminePlus. To turn it off, open \
		       Windows Security, go to App & browser control, then Smart App Control \
		       settings. Windows won't let you turn it back on without resetting your \
		       PC, so only do this if you're fine with that."
	},
	MacroText {
		old_name: "Forge end of life",
		name: "Forge end of life",
		old_body: "We don't update our Forge mods anymore. OneClient has the current \
		           versions of our mods, so please switch to it.",
		body: "We don't update our Forge mods anymore. Vexmine Client has the current \
		       versions of our mods, so please switch to it."
	},
	MacroText {
		old_name: "Unsupported: other clients",
		name: "Unsupported: other clients",
		old_body: "We can only help with our mods on OneClient or a normal Fabric \
		           setup. For problems with another client, please contact that client's \
		           support.",
		body: "We can only help with our mods on Vexmine Client or a normal Fabric \
		       setup. For problems with another client, please contact that client's \
		       support."
	},
	MacroText {
		old_name: "Known conflict: Sodium version mismatch",
		name: "Known conflict: Sodium version mismatch",
		old_body: "Your Sodium version doesn't match what Iris or another mod needs, so \
		           the game can't start. Remove the copies of Sodium and Iris you added \
		           yourself so OneClient's versions are used, or update both to versions \
		           made for each other.",
		body: "Your Sodium version doesn't match what Iris or another mod needs, so the \
		       game can't start. Remove the copies of Sodium and Iris you added yourself \
		       so Vexmine Client's versions are used, or update both to versions made \
		       for each other."
	},
	MacroText {
		old_name: "Known conflict: Noisium",
		name: "Known conflict: Noisium",
		old_body: "Noisium clashes with Fast Noise, which OneClient already includes. \
		           Remove Noisium and try again.",
		body: "Noisium clashes with Fast Noise, which Vexmine Client already includes. \
		       Remove Noisium and try again."
	}
];

/// Only touches macros nobody has reworded
const RENAME_MACRO: &str =
	"UPDATE support_macros SET name = $3, body = $4 WHERE name = $1 AND body = $2";

#[async_trait::async_trait]
impl MigrationTrait for Migration {
	async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
		let db = manager.get_connection();
		for (slug, old, new) in PROJECTS {
			db.execute(Statement::from_sql_and_values(
				DbBackend::Postgres,
				RENAME_PROJECT,
				[(*slug).into(), (*old).into(), (*new).into()]
			))
			.await?;
		}
		db.execute_unprepared(ADD_MOD_ID).await?;
		for text in MACROS {
			db.execute(Statement::from_sql_and_values(
				DbBackend::Postgres,
				RENAME_MACRO,
				[
					text.old_name.into(),
					text.old_body.into(),
					text.name.into(),
					text.body.into()
				]
			))
			.await?;
		}
		Ok(())
	}

	async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
		let db = manager.get_connection();
		for text in MACROS {
			db.execute(Statement::from_sql_and_values(
				DbBackend::Postgres,
				RENAME_MACRO,
				[
					text.name.into(),
					text.body.into(),
					text.old_name.into(),
					text.old_body.into()
				]
			))
			.await?;
		}
		db.execute_unprepared(REMOVE_MOD_ID).await?;
		for (slug, old, new) in PROJECTS {
			db.execute(Statement::from_sql_and_values(
				DbBackend::Postgres,
				RENAME_PROJECT,
				[(*slug).into(), (*new).into(), (*old).into()]
			))
			.await?;
		}
		Ok(())
	}
}
