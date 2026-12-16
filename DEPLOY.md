# Deploying Vexmine+ on Coolify

Vexmine Client and VexminePlus talk to this backend at `https://plus.lonean.dev`. One
Coolify resource runs it from [`docker-compose.yaml`](docker-compose.yaml):

- **backend**: the server, from the `ghcr.io/loneann/plus-backend` image
- **postgres**: PostgreSQL 17. The backend creates and migrates its tables on start

Uploaded files (cosmetics, skins, emotes) go to S3-compatible storage outside the
server. These steps use Cloudflare R2, but any S3 API with path-style addressing works.

## 1. The image

[`image.yaml`](.github/workflows/image.yaml) builds the image on every push to `main`
and publishes it to GitHub's container registry. Two things to do once:

1. GitHub leaves workflows off on a new fork. Turn them on in the repository's
   **Actions** tab.
2. After the first build, open the package (the repository's **Packages** section),
   then **Package settings → Change visibility → Public**, so Coolify can pull it
   without registry credentials. The code is public anyway.

## 2. Storage (Cloudflare R2)

1. **R2 → Create bucket**, named for example `vexmineplus`.
2. In the bucket's **Settings → Custom Domains**, connect `assets.lonean.dev`. Players
   download cosmetics from there.
3. **R2 → Manage API tokens → Create API token** with **Object Read & Write** for this
   bucket only. Keep the Access Key ID and Secret Access Key for step 3. The endpoint
   is `https://<account id>.r2.cloudflarestorage.com`.

## 3. Coolify

1. **New Resource → Public Repository**: `https://github.com/Loneann/plus-backend`,
   branch `main`.
2. **Build Pack: Docker Compose**, Docker Compose Location `/docker-compose.yaml`.
3. Under **Environment Variables**, fill in what Coolify asks for:

   | Variable | Value |
   | --- | --- |
   | `S3_BUCKET_NAME` | `vexmineplus` |
   | `S3_BUCKET_ENDPOINT` | `https://<account id>.r2.cloudflarestorage.com` |
   | `S3_PUBLIC_URL` | `https://assets.lonean.dev` |
   | `S3_ACCESS_KEY_ID` | the R2 token's Access Key ID |
   | `S3_SECRET_ACCESS_KEY` | the R2 token's Secret Access Key |

   Coolify generates the database user and password and the link salt itself.
4. Give the **backend** service the domain `https://plus.lonean.dev:8080`. The `:8080`
   only tells the proxy which container port to use; players still connect on 443.
5. **Deploy**.

## 4. DNS (Cloudflare)

Add an `A` record `plus` pointing at the server's IP address, with proxy status
**DNS only**. Coolify then gets the HTTPS certificate itself. Proxying through
Cloudflare would also work, but the backend would then see Cloudflare's addresses
instead of the players', which breaks rate limiting.

## 5. Check it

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
| Support tickets | `MESSAGE_ENCRYPTION_KEYS`, `MESSAGE_ENCRYPTION_KEY_ID` |
| World hosting and party voice | `EOS_TRUSTED_CLIENT_ID`, `EOS_TRUSTED_CLIENT_SECRET`, `EOS_DEPLOYMENT_ID` |
| Instance cloud sync | `ONECLIENT_SYNC_BUCKET`, a second, private bucket |

Accounts, friends, chat, parties and free cosmetics need none of them.

## Backups

All accounts, friends and messages live in the `postgres-data` volume. Set up
scheduled backups for the `postgres` service in Coolify before players depend on it.
