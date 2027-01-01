use sea_orm_migration::{
	prelude::*,
	sea_orm::{DbBackend, Statement}
};

#[derive(DeriveMigrationName)]
pub struct Migration;

struct MacroText {
	name: &'static str,
	/// As `m20261226_s10_support_macro_urchin` and
	/// `m20261231_a_support_macros_common` write it
	upstream: &'static str,
	ours: &'static str
}

const MACROS: &[MacroText] = &[
	MacroText {
		name: "Urchin tags and appeals",
		upstream:
			"Urchin isn't run by Polyfrost, so we can't see, change or remove its tags. \
			 To appeal a tag, please ask in Urchin's own Discord server.",
		ours:
			"Urchin isn't run by Lonean, so we can't see, change or remove its tags. To \
			 appeal a tag, please ask in Urchin's own Discord server."
	},
	MacroText {
		name: "Disable external mods",
		upstream:
			"Let's check if a mod you added is causing this:\n1. In OneClient, open your \
			 instance and go to Mods, then the Local tab.\n2. Right-click any mod and \
			 pick Select all, then press Disable.\n3. Do the same in the Online tab.\n4. \
			 Start the game and try again.\nYour mods aren't deleted. You can turn them \
			 back on the same way. Did that fix it?",
		ours:
			"Let's check if a mod you added is causing this:\n1. In Vexmine Client, open \
			 your instance and go to Mods, then the Local tab.\n2. Right-click any mod \
			 and pick Select all, then press Disable.\n3. Do the same in the Online \
			 tab.\n4. Start the game and try again.\nYour mods aren't deleted. You can \
			 turn them back on the same way. Did that fix it?"
	},
	MacroText {
		name: "Find the mod causing it",
		upstream:
			"OneClient can find the mod that causes this for you:\n1. Close the game. In \
			 OneClient, open your instance's Settings.\n2. Next to Mod Diagnostics, \
			 press Start the process, then Start.\n3. Launch the game, check if the \
			 problem happens, close it and answer the question.\n4. Repeat until it \
			 names a mod.\nYour mods are put back when it ends. Which mod did it find?",
		ours:
			"Vexmine Client can find the mod that causes this for you:\n1. Close the \
			 game. In Vexmine Client, open your instance's Settings.\n2. Next to Mod \
			 Diagnostics, press Start the process, then Start.\n3. Launch the game, \
			 check if the problem happens, close it and answer the question.\n4. Repeat \
			 until it names a mod.\nYour mods are put back when it ends. Which mod did \
			 it find?"
	},
	MacroText {
		name: "Verify files",
		upstream:
			"Some of the game's files may be broken or missing. Close the game, open \
			 your instance's Settings in OneClient and press Verify Files. It takes a \
			 few minutes and downloads anything broken again. Then start the game and \
			 let us know if it still happens.",
		ours:
			"Some of the game's files may be broken or missing. Close the game, open \
			 your instance's Settings in Vexmine Client and press Verify Files. It takes \
			 a few minutes and downloads anything broken again. Then start the game and \
			 let us know if it still happens."
	},
	MacroText {
		name: "Open the instance folder",
		upstream:
			"To open your instance's folder, go to your instances in OneClient, pick the \
			 instance and press the folder button next to Launch. Your mods, config, \
			 logs and crash-reports folders are in there.",
		ours:
			"To open your instance's folder, go to your instances in Vexmine Client, \
			 pick the instance and press the folder button next to Launch. Your mods, \
			 config, logs and crash-reports folders are in there."
	},
	MacroText {
		name: "Add your own mods",
		upstream:
			"You can add your own mods to an instance. In OneClient, open the instance \
			 and go to Mods:\n- To download one, open the Online tab and press Add \
			 Content.\n- If you already have the file, open the Local tab and press Add \
			 from file, or drag the file onto the window.\nThe mod has to be made for \
			 the same Minecraft version and loader as the instance.",
		ours:
			"You can add your own mods to an instance. In Vexmine Client, open the \
			 instance and go to Mods:\n- To download one, open the Online tab and press \
			 Add Content.\n- If you already have the file, open the Local tab and press \
			 Add from file, or drag the file onto the window.\nThe mod has to be made \
			 for the same Minecraft version and loader as the instance."
	},
	MacroText {
		name: "Copy mods to another version",
		upstream:
			"OneClient can copy mods, resource packs and shaders you installed in the \
			 launcher to another instance. Close the game, open the Settings of the \
			 instance you want to copy to, press Migrate... and pick the instance to \
			 copy from. That one isn't changed.",
		ours:
			"Vexmine Client can copy mods, resource packs and shaders you installed in \
			 the launcher to another instance. Close the game, open the Settings of the \
			 instance you want to copy to, press Migrate... and pick the instance to \
			 copy from. That one isn't changed."
	},
	MacroText {
		name: "Share an instance",
		upstream:
			"To share your setup, open your instance's Settings in OneClient and press \
			 Share... next to Share Instance. You get a code friends can use in \
			 OneClient, or you can save it as a file for other launchers. Your worlds \
			 aren't included.",
		ours:
			"To share your setup, open your instance's Settings in Vexmine Client and \
			 press Share... next to Share Instance. You get a code friends can use in \
			 Vexmine Client, or you can save it as a file for other launchers. Your \
			 worlds aren't included."
	}
];

/// Skips macros staff have changed.
const RENAME: &str =
	"UPDATE support_macros SET body = $3 WHERE name = $1 AND body = $2";

async fn rename(
	db: &SchemaManagerConnection<'_>,
	name: &str,
	from: &str,
	to: &str
) -> Result<(), DbErr> {
	db.execute(Statement::from_sql_and_values(
		DbBackend::Postgres,
		RENAME,
		[name.into(), from.into(), to.into()]
	))
	.await?;
	Ok(())
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
	async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
		let db = manager.get_connection();
		for text in MACROS {
			rename(db, text.name, text.upstream, text.ours).await?;
		}
		Ok(())
	}

	async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
		let db = manager.get_connection();
		for text in MACROS {
			rename(db, text.name, text.ours, text.upstream).await?;
		}
		Ok(())
	}
}
