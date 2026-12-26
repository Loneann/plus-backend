use sea_orm_migration::{
	prelude::*,
	sea_orm::{DbBackend, Statement}
};

#[derive(DeriveMigrationName)]
pub struct Migration;

/// A macro's name and body
type Text = (&'static str, &'static str);

struct MacroText {
	/// As `m20261216_s40_support_macros_rewrite` writes it
	upstream: Text,
	/// As `m20261227_000000_vexmine_support_names` left it. Databases that ran
	/// that migration before the rewrite still hold this, because the rewrite
	/// skips macros whose text it doesn't know
	earlier: Option<Text>,
	ours: Text
}

const EARLIER: &[Text] = &[
	(
		"Smart App Control blocks VexminePlus",
		"Windows Smart App Control is blocking VexminePlus. To turn it off, open \
		 Windows Security, go to App & browser control, then Smart App Control settings. \
		 Windows won't let you turn it back on without resetting your PC, so only do \
		 this if you're fine with that."
	),
	(
		"Forge end of life",
		"We don't update our Forge mods anymore. Vexmine Client has the current \
		 versions of our mods, so please switch to it."
	),
	(
		"Unsupported: other clients",
		"We can only help with our mods on Vexmine Client or a normal Fabric setup. For \
		 problems with another client, please contact that client's support."
	),
	(
		"Known conflict: Sodium version mismatch",
		"Your Sodium version doesn't match what Iris or another mod needs, so the game \
		 can't start. Remove the copies of Sodium and Iris you added yourself so Vexmine \
		 Client's versions are used, or update both to versions made for each other."
	),
	(
		"Known conflict: Noisium",
		"Noisium clashes with Fast Noise, which Vexmine Client already includes. Remove \
		 Noisium and try again."
	)
];

const MACROS: &[MacroText] = &[
	MacroText {
		upstream: (
			"Send the launcher log",
			"Could you send the launcher's newest log file? In OneClient, Ctrl+Shift+O \
			 opens the logs folder (Cmd+Shift+O on a Mac)."
		),
		earlier: None,
		ours: (
			"Send the launcher log",
			"Could you send the launcher's newest log file? In Vexmine Client, \
			 Ctrl+Shift+O opens the logs folder (Cmd+Shift+O on a Mac)."
		)
	},
	MacroText {
		upstream: (
			"Turn off your own mods",
			"Mods you add yourself can clash with ours. Please turn them off and try \
			 again:\n{{os}}\n{{oneclient}}\nIn OneClient, open your instance's mods, go \
			 to the Local and Online tabs and turn off everything \
			 there.\n{{vanilla}}\nMove the mods you added yourself out of your mods \
			 folder.\n{{/os}}\nIf that fixes it, turn them back on a few at a time until \
			 the problem comes back. The last ones you turned on are the cause. Let us \
			 know which one it was."
		),
		earlier: None,
		ours: (
			"Turn off your own mods",
			"Mods you add yourself can clash with ours. Please turn them off and try \
			 again:\n{{os}}\n{{oneclient}}\nIn Vexmine Client, open your instance's \
			 mods, go to the Local and Online tabs and turn off everything \
			 there.\n{{vanilla}}\nMove the mods you added yourself out of your mods \
			 folder.\n{{/os}}\nIf that fixes it, turn them back on a few at a time until \
			 the problem comes back. The last ones you turned on are the cause. Let us \
			 know which one it was."
		)
	},
	MacroText {
		upstream: (
			"Fix is out",
			"{{os}}\n{{oneclient}}\nA fix for this is out. Fully close OneClient and \
			 open it again to get it, then let us know if it still \
			 happens.\n{{vanilla}}\nA fix for this is out. Update the mod and restart \
			 the game, then let us know if it still happens.\n{{/os}}"
		),
		earlier: None,
		ours: (
			"Fix is out",
			"{{os}}\n{{oneclient}}\nA fix for this is out. Fully close Vexmine Client \
			 and open it again to get it, then let us know if it still \
			 happens.\n{{vanilla}}\nA fix for this is out. Update the mod and restart \
			 the game, then let us know if it still happens.\n{{/os}}"
		)
	},
	MacroText {
		upstream: (
			"Promo codes",
			"Promo codes go in at checkout on the store: https://store.polyfrost.org. \
			 Add what you want to your cart, and you'll see a box for the code before \
			 you pay."
		),
		earlier: None,
		ours: (
			"Promo codes",
			"Promo codes go in at checkout on the store. Add what you want to your \
			 cart, and you'll see a box for the code before you pay."
		)
	},
	MacroText {
		upstream: (
			"Launcher shows a blank window",
			"{{os}}\n{{windows}}\nLet's switch the launcher to a different \
			 renderer:\n1. Press Win+R, type cmd and press Enter.\n2. Run `setx \
			 FREYA_RENDERER vulkan`\n3. Fully close OneClient, including its tray icon, \
			 and open it again.\n\nIf it's still blank, do the same with `setx \
			 FREYA_RENDERER software`. On a laptop with two graphics cards, also set \
			 OneClient to the dedicated one in Windows Settings > System > Display > \
			 Graphics.\n{{macos}}\nCould you send a screenshot of the window and the \
			 newest file from `~/Library/Application Support/Polyfrost/OneClient/logs`? \
			 In Finder, press Cmd+Shift+G and paste that path.\n{{linux}}\nCould you \
			 send a screenshot of the window and the newest file from \
			 `~/.local/share/Polyfrost/OneClient/logs`?\n{{/os}}"
		),
		earlier: None,
		ours: (
			"Launcher shows a blank window",
			"{{os}}\n{{windows}}\nLet's switch the launcher to a different \
			 renderer:\n1. Press Win+R, type cmd and press Enter.\n2. Run `setx \
			 FREYA_RENDERER vulkan`\n3. Fully close Vexmine Client, including its tray \
			 icon, and open it again.\n\nIf it's still blank, do the same with `setx \
			 FREYA_RENDERER software`. On a laptop with two graphics cards, also set \
			 Vexmine Client to the dedicated one in Windows Settings > System > Display \
			 > Graphics.\n{{macos}}\nCould you send a screenshot of the window and the \
			 newest file from `~/Library/Application Support/Lonean/VexmineClient/logs`? \
			 In Finder, press Cmd+Shift+G and paste that path.\n{{linux}}\nCould you \
			 send a screenshot of the window and the newest file from \
			 `~/.local/share/Lonean/VexmineClient/logs`?\n{{/os}}"
		)
	},
	MacroText {
		upstream: (
			"Opera download fails",
			"Opera, including Opera GX, often breaks our download page. Please download \
			 OneClient with another browser, like Chrome, Firefox or Edge: \
			 https://polyfrost.org/projects/oneclient"
		),
		earlier: None,
		ours: (
			"Opera download fails",
			"Opera, including Opera GX, often breaks our download page. Please download \
			 Vexmine Client with another browser, like Chrome, Firefox or Edge."
		)
	},
	MacroText {
		upstream: (
			"Smart App Control",
			"Windows Smart App Control is blocking part of PolyPlus. You can turn it \
			 off in Windows Security, under App & browser control, then Smart App \
			 Control settings. Read the note on that page before you do."
		),
		earlier: Some(EARLIER[0]),
		ours: (
			"Smart App Control",
			"Windows Smart App Control is blocking part of VexminePlus. You can turn it \
			 off in Windows Security, under App & browser control, then Smart App \
			 Control settings. Read the note on that page before you do."
		)
	},
	MacroText {
		upstream: (
			"Memory: about 4 GB",
			"Giving Minecraft more memory doesn't make it faster, and more than 8 GB \
			 often makes stutter worse. 4 GB suits most setups, or 3 GB if your PC has 8 \
			 GB of RAM or less. In OneClient it's under Settings, then Minecraft \
			 settings, then Memory."
		),
		earlier: None,
		ours: (
			"Memory: about 4 GB",
			"Giving Minecraft more memory doesn't make it faster, and more than 8 GB \
			 often makes stutter worse. 4 GB suits most setups, or 3 GB if your PC has 8 \
			 GB of RAM or less. In Vexmine Client it's under Settings, then Minecraft \
			 settings, then Memory."
		)
	},
	MacroText {
		upstream: (
			"Forge 1.8.9 and 1.12 mods",
			"We don't update our Forge 1.8.9 and 1.12 mods anymore, apart from critical \
			 fixes. Their Fabric (Ornithe) versions for 1.8.9 come with OneClient and \
			 are on Modrinth too."
		),
		earlier: Some(EARLIER[1]),
		ours: (
			"Forge 1.8.9 and 1.12 mods",
			"We don't update our Forge 1.8.9 and 1.12 mods anymore, apart from critical \
			 fixes. Their Fabric (Ornithe) versions for 1.8.9 come with Vexmine Client \
			 and are on Modrinth too."
		)
	},
	MacroText {
		upstream: (
			"Unsupported: offline accounts and cracked launchers",
			"OneClient needs a Microsoft account that owns Minecraft: Java Edition. \
			 Once one is signed in, you can add offline accounts too, under Settings, \
			 then Accounts. Cracked launchers like TLauncher aren't supported, and we \
			 can't help with problems on those setups."
		),
		earlier: None,
		ours: (
			"Unsupported: offline accounts and cracked launchers",
			"Vexmine Client needs a Microsoft account that owns Minecraft: Java \
			 Edition. Once one is signed in, you can add offline accounts too, under \
			 Settings, then Accounts. Cracked launchers like TLauncher aren't supported, \
			 and we can't help with problems on those setups."
		)
	},
	MacroText {
		upstream: (
			"Unsupported: other clients",
			"We can only help with our mods on OneClient or a regular Fabric setup. For \
			 problems with another client, please contact that client's support."
		),
		earlier: Some(EARLIER[2]),
		ours: (
			"Unsupported: other clients",
			"We can only help with our mods on Vexmine Client or a regular Fabric \
			 setup. For problems with another client, please contact that client's \
			 support."
		)
	},
	MacroText {
		upstream: (
			"Known conflict: Sodium and Iris versions",
			"Your Sodium and Iris versions don't match, so the game can't start. Remove \
			 any Sodium or Iris you added yourself so OneClient's own versions are used. \
			 If you need your own copies, update both to versions made for each other."
		),
		earlier: Some(EARLIER[3]),
		ours: (
			"Known conflict: Sodium and Iris versions",
			"Your Sodium and Iris versions don't match, so the game can't start. Remove \
			 any Sodium or Iris you added yourself so Vexmine Client's own versions are \
			 used. If you need your own copies, update both to versions made for each \
			 other."
		)
	},
	MacroText {
		upstream: (
			"Known conflict: Krypton",
			"Krypton is known to clash with OneClient. Remove it and try again."
		),
		earlier: None,
		ours: (
			"Known conflict: Krypton",
			"Krypton is known to clash with Vexmine Client. Remove it and try again."
		)
	},
	MacroText {
		upstream: (
			"Known conflict: Noisium",
			"Noisium clashes with Fast Noise, which OneClient already includes and \
			 which does the same job. Remove Noisium and try again."
		),
		earlier: Some(EARLIER[4]),
		ours: (
			"Known conflict: Noisium",
			"Noisium clashes with Fast Noise, which Vexmine Client already includes and \
			 which does the same job. Remove Noisium and try again."
		)
	},
	MacroText {
		upstream: (
			"Known conflict: Vitrail",
			"Older versions of Polydium and PolyPlus crash with Vitrail. Update both to \
			 the newest version and try again. If it still crashes, turn Vitrail off and \
			 let us know."
		),
		earlier: None,
		ours: (
			"Known conflict: Vitrail",
			"Older versions of Polydium and VexminePlus crash with Vitrail. Update both \
			 to the newest version and try again. If it still crashes, turn Vitrail off \
			 and let us know."
		)
	},
	MacroText {
		upstream: (
			"Launcher debug log (slow or stuck downloads)",
			"Let's get a more detailed log:\n1. In OneClient, open Settings, then \
			 Developer options, and turn on Log Debug Info.\n2. Fully close OneClient \
			 and open it again.\n3. Try the download again.\n4. Press Ctrl+Shift+O \
			 (Cmd+Shift+O on a Mac) and send the newest log file.\n\nTurn Log Debug Info \
			 back off afterwards, since debug logs get big fast."
		),
		earlier: None,
		ours: (
			"Launcher debug log (slow or stuck downloads)",
			"Let's get a more detailed log:\n1. In Vexmine Client, open Settings, then \
			 Developer options, and turn on Log Debug Info.\n2. Fully close Vexmine \
			 Client and open it again.\n3. Try the download again.\n4. Press \
			 Ctrl+Shift+O (Cmd+Shift+O on a Mac) and send the newest log file.\n\nTurn \
			 Log Debug Info back off afterwards, since debug logs get big fast."
		)
	},
	MacroText {
		upstream: (
			"OneClient mods missing in a custom or imported instance",
			"Custom and imported instances don't come with OneClient's mods. Create a \
			 new instance and pick OneClient, and they're added for you. To bring your \
			 own mods over, open your old instance's settings and use Migrate to copy \
			 them into the new one. Mods you added as files need adding again by hand."
		),
		earlier: None,
		ours: (
			"Vexmine Client mods missing in a custom or imported instance",
			"Custom and imported instances don't come with Vexmine Client's mods. \
			 Create a new instance and pick Vexmine Client, and they're added for you. \
			 To bring your own mods over, open your old instance's settings and use \
			 Migrate to copy them into the new one. Mods you added as files need adding \
			 again by hand."
		)
	}
];

/// Only touches macros nobody has reworded
const RENAME: &str = "UPDATE support_macros SET name = $3, body = $4 WHERE name = $1 AND \
                      body = $2 AND ($3 = $1 OR NOT EXISTS (SELECT 1 FROM \
                      support_macros WHERE name = $3))";

async fn rename(
	db: &SchemaManagerConnection<'_>,
	from: Text,
	to: Text
) -> Result<(), DbErr> {
	db.execute(Statement::from_sql_and_values(
		DbBackend::Postgres,
		RENAME,
		[from.0.into(), from.1.into(), to.0.into(), to.1.into()]
	))
	.await?;
	Ok(())
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
	async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
		let db = manager.get_connection();
		for text in MACROS {
			rename(db, text.upstream, text.ours).await?;
			if let Some(earlier) = text.earlier {
				rename(db, earlier, text.ours).await?;
			}
		}
		Ok(())
	}

	async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
		let db = manager.get_connection();
		for text in MACROS {
			rename(db, text.ours, text.upstream).await?;
		}
		Ok(())
	}
}
