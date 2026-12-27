# Deploying Vexmine+ on Coolify

Vexmine Client and VexminePlus talk to this backend at `https://plus.lonean.dev`. One
Coolify resource runs it from [`docker-compose.yaml`](docker-compose.yaml):

- **backend**: the server, from the `ghcr.io/loneann/plus-backend` image
- **postgres**: PostgreSQL 17. The backend creates and migrates its tables on start
- **storage**: [SeaweedFS](https://github.com/seaweedfs/seaweedfs), an S3-compatible
  file store for uploaded cosmetics, skins and emotes. Players download them from
  `https://assets.lonean.dev`; only the backend can write
- **storage-setup**: creates the bucket on each deploy, then exits

Coolify generates every password and key. Nothing has to be filled in.

## 1. The image

[`image.yaml`](.github/workflows/image.yaml) builds the image on every push to `main`
and publishes it to GitHub's container registry. After the first build, open the
package (the repository's **Packages** section), then **Package settings → Change
visibility → Public**, so Coolify can pull it without registry credentials. The code
is public anyway.

## 2. DNS (Cloudflare)

Two `A` records pointing at the server's IP address, both with proxy status **DNS
only**:

- `plus`, for the backend
- `assets`, for downloads from storage

Coolify then gets the HTTPS certificates itself. Proxying through Cloudflare would also
work, but the backend would then see Cloudflare's addresses instead of the players',
which breaks rate limiting.

## 3. Coolify

1. **New Resource → Public Repository**: `https://github.com/Loneann/plus-backend`,
   branch `main`.
2. **Build Pack: Docker Compose**, Docker Compose Location `/docker-compose.yaml`.
3. Give the services their domains:
   - **backend**: `https://plus.lonean.dev:8080`
   - **storage**: `https://assets.lonean.dev:8333`

   Uploads are linked from `https://assets.lonean.dev/vexmineplus`. With another storage
   domain or bucket name, set `S3_PUBLIC_URL` to match, or cosmetics and covers won't load.

   The port only tells the proxy which container port to use; players still connect
   on 443.
4. **Deploy**.

## 4. Check it

- `https://plus.lonean.dev/openapi.json` answers with the API description.
- In the game, VexminePlus signs in on its own: the Social and Cosmetics menus open
  instead of failing.

## Updating

Push to `main`, wait for the image to build, then **Redeploy** in Coolify, which pulls
the new image.

## Switched off until configured

| Feature | Settings |
| --- | --- |
| Store and priced cosmetics | `PAYNOW_API_KEY`, `PAYNOW_STORE_ID`, `PAYNOW_WEBHOOK_SECRET`, `PAYNOW_RETURN_URL`, `PAYNOW_CANCEL_URL` |
| Discord account linking | `DISCORD_CLIENT_ID`, `DISCORD_CLIENT_SECRET`, `DISCORD_REDIRECT_URI` |
| Welcome chat in Social | `SPECIAL_CHAT_TARGETS` (Minecraft UUIDs), `SPECIAL_CHAT_AUTO_REPLY` (the message) |
| World hosting and party voice | `EOS_TRUSTED_CLIENT_ID`, `EOS_TRUSTED_CLIENT_SECRET`, `EOS_DEPLOYMENT_ID` |
| Instance cloud sync | `ONECLIENT_SYNC_BUCKET`, a second, private bucket |

Accounts, friends, chat, parties and free cosmetics need none of them.

## Backups

Everything lives in three Docker volumes on the server: `postgres-data` (accounts,
friends, messages), `storage-data` (uploaded files) and `backend-data` (settings). Back
them up before players depend on them.

Also save a copy of `SERVICE_REALBASE64_32_MESSAGES` from Coolify's Environment Variables
somewhere safe. It encrypts chat messages and support tickets, so a database backup can't
be read without it. Don't change it: older messages would become unreadable.
