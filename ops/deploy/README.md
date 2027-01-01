# Private releases

Only Caddy listens on the host, at `https://localhost:8443` on IPv4 loopback
for the bundled project and port 8444 for the optional paired rehearsal.
It uses a local certificate authority. The blog runs on an internal Docker
network with a read-only filesystem. Both publishing and automated deployment
are off by default. Neither switch opens public web ports.

## Test without Huawei Cloud

From the repository root run `make deploy-test` with Bazel, Python 3.9+, Docker
and Docker Compose with [`!override` support](https://docs.docker.com/reference/compose-file/merge/).
ARM hosts need Linux/amd64 emulation. The test builds the standalone
image, checks it, pushes it to a temporary loopback
registry and pulls it by digest. The test creates a second image with an
invalid content directory and checks both failure paths.

- A broken first release must leave no running site or release record.
- A failed replacement must restore the previous digest and filing text,
  pass the HTTPS checks again and report the candidate failure. The filing
  number in this test is synthetic.

The rehearsal uses a unique Compose project and temporary ports. On macOS
a second registry endpoint serves the same volume on Docker Desktop's VM
loopback. The test removes its containers, volumes and registry references.
The regular `rust-blog:local` image stays available.

## Rehearse the domain without publishing it

`make deploy-test` also starts a separate project using the tested digest
and a synthetic filing. It layers `compose.production.yaml` and then
`compose.rehearsal.yaml` over the private base. The harness checks that the
only published ports are ephemeral IPv4 loopback ports before starting.
Caddy imports the production route under [local_certs](https://caddyserver.com/docs/caddyfile/options#local-certs).
The client trusts only that project's CA for these requests. It connects to
127.0.0.1 with the real Host and TLS name, without changing DNS or following
redirects. It checks the HTTP redirect, the filing link, RSS channel and
item URLs, article GUIDs, home → article → tag navigation, health, CSS and
the denial of access to metrics.

## Production acceptance after approval

Keep the default Compose file and the timer on the private project.
The production overlay requires an explicit `BLOG_PUBLISH_IP` and
`BLOG_ICP_NUMBER` alongside the verified digest. It replaces the private
port mapping with HTTP and HTTPS and uses [Caddy automatic HTTPS](https://caddyserver.com/docs/automatic-https).
Applying that overlay without the rehearsal overlay is a separate launch
decision. Wait for approval, verify the real filing link privately and
confirm DNS, firewall and certificate readiness first.

At launch use a separate project and persistent Caddy volumes. Read the
approved number from the same host file used for private verification. The
chosen address must allow loopback checks as well as the approved traffic.
After issuance, run `python3 -B -m ops.deploy.domain` on the host. It checks
the real domain over loopback on ports 80 and 443 using system trust.
The private release verifier continues to expect localhost. Never point
the private timer at the production project. Verify public reachability
separately from a mainland connection, record the SHA and digest and keep
the last verified release available for recovery.

## Enable private SWR publishing

1. Confirm the host runs x86-64 Linux and supports Docker Compose. Prepare a
   **private** regional [Huawei SWR repository](https://support.huaweicloud.com/usermanual-swr/swr_01_0011.html).
   Give the CI identity push and pull access to this repository and give the
   host a separate pull-only identity. Verify visibility in SWR before enabling CI.
2. Set the GitHub Actions repository variable `SWR_REPOSITORY` to the full
   repository path, for example `swr.cn-east-3.myhuaweicloud.com/my-org/rust-blog`.
   Use the registry login values issued for the CI identity as repository
   secrets `SWR_USERNAME` and `SWR_PASSWORD`. Keep the host login separate.
3. Set the repository variable `SWR_PUBLISH_ENABLED` to `true` when ready.
   Leave it unset or set it to `false` to skip future publication.
4. After a successful push CI run on the current `master`, check the
   **Publish and deploy privately** run summary. It records the commit and the
   immutable image reference after the registry pull succeeds. PRs and
   manually dispatched CI runs cannot publish. Leave `PRIVATE_DEPLOY_ENABLED`
   unset until you verify a manual deployment on the host.

## Post releases

`SWR_PUBLISH_ENABLED=true` gates the publication workflow, including uploads.
PRs and manual CI runs only validate. The workflow checks the triggering
push attempt, its required jobs and the current `master` SHA. It rebuilds
from that checkout and never consumes PR artifacts. Use `[skip swr]` to
skip the whole publication.

| Change | Default (bundled host) | `POST_RELEASES_ENABLED=true` |
| --- | --- | --- |
| Only tracked regular `content/posts/*.md` | Verify and upload a preview tar. No image or deployment. | Upload a tar paired with the compatible application digest. No image build or SWR login. |
| Program, mixed, unknown base or bootstrap | Test and push the bundled image under the commit tag. | Test the exact archive on a read-only mount, push the app under `app-<commit>`, then upload the matching tar. |

**Leave the new switch unset until the host supports both paths.** A preview
does not update the running blog. Switching to paired publication disables
the legacy SSH job. The current timer ignores the `publish-pair` job.
Prepare the new receiver and perform the private [§4.14](../../SPEC.md#414-independent-post-releases-and-hot-reload-planned)
rehearsal before enabling automatic activation. To return to bundled
publication, unset the switch and publish a full change.

The split path looks for a verified pair in the last ten successful
publication runs on `master`. A reusable record needs the correct repository,
an ancestor with matching non-post inputs, the matching run attempt, a
successful upload step and a live artifact. A skipped or failed program
change leaves different inputs and forces full push CI. Missing or expired
evidence also forces a full build. If evidence disappears between CI and
publication, the release stops. Re-run all push jobs for the current SHA.

Use the publication run ID, artifact ID and artifact digest from Actions.
The upload contains one `<commit>.tar`. Its SHA-256 covers the tar itself
and is distinct from the outer Actions artifact digest. A paired artifact
name records `posts-v1-<attempt>-<repository SHA-256>-<image SHA-256>-<tar SHA-256>`
using lowercase hex. The repository field hashes the configured SWR
repository string. A `preview-v1-` artifact has no application binding
and cannot authorize an update.

### Test the paired receiver locally

Run `make posts-test` with Docker Compose, Bazel and Python 3.9+. This uses
temporary posts, a simulated publication and an isolated loopback port.
The actual compiler, tar verifier, application and Caddy run locally. No
SWR login, GitHub access or host configuration is required. The full CI
path runs this test. A post-only PR still uses `make content-test`.

The test rejects a first release, then publishes, edits and withdraws
under concurrent reads. It fails verification after switching, interrupts
the receiver before confirmation and changes the filing number. It checks
the restored catalog, vanished routes and unchanged reader identity during
content updates. This short test cannot establish performance parity.

### Private paired rehearsal after approval

Keep the bundled project and its release records intact. Leave both the
new timer and paired publication disabled during local testing. For an
approved private rehearsal on Linux/amd64, use a separate project.

1. Install the reviewed `ops/` tree under `/opt/rust-blog-posts` as root.
   From the same revision build `bazel build --config=image //crates/content-bundle:bin`.
   Install the resulting `bazel-bin/crates/content-bundle/bin` as
   `/opt/rust-blog-posts/bin/content-bundle`. Keep this tree root-owned.
   Create `/root/.local/state/rust-blog-posts` with mode 0700. Do not place
   credentials in this directory or inside the mounted `content/` tree.
2. Reuse the private repository setting, optional filing number and encrypted
   SWR pull configuration described below. Provision a repository-scoped
   token with read-only Actions and Contents access as the encrypted systemd
   credential `github-token` in `/etc/credstore.encrypted/rust-blog-actions`.
   Install `rust-blog-posts.service` and `rust-blog-posts.timer` under
   `/etc/systemd/system` and reload systemd. Keep the timer disabled.
3. After approval, use paired publication for a full application change
   first. Run `systemctl start rust-blog-posts.service` once and review
   `journalctl -u rust-blog-posts.service`. Check the verified pair at
   `https://localhost:8444`. Repeat manually for a post edit and withdrawal.
   Check the [performance and rollback gates](../../SPEC.md#414-independent-post-releases-and-hot-reload-planned)
   before enabling five-minute polling. This project never replaces the
   port 8443 listener or opens a public endpoint.

`snapshots.json` records up to two confirmed pairs and any pending or
rejected candidate. The receiver repairs pending state locally before
requesting GitHub data. After a restart the reader waits for that recovery.
Content-only changes replace the relative `current` symlink without pulling
an image or restarting the reader. A changed image or filing number pauses
the old reader before activation and can briefly interrupt service.

If activation fails, the receiver verifies the last confirmed pair again
or takes a failed first release offline. If recovery fails, preserve the
journal, both images and the release directories. Stop the timer, inspect
the service log, repair local disk or Docker availability and run the service
once to retry recovery. Publish a corrected commit for a rejected pair.
To revert a confirmed post, revert its source change through review and
publish the resulting commit. Never edit a release directory in place.

## Verify on the private host

Use a checkout of the recorded commit, a local Docker daemon, Python 3.9+,
Make and one deployment user. Authenticate with `docker login <regional-registry-host>`
using the host's pull-only identity. Run these commands at the checkout root.
Replace the example with the complete image reference from the run summary.

```sh
export BLOG_IMAGE='swr.cn-east-3.myhuaweicloud.com/my-org/rust-blog@sha256:<64 hex digits>'
make deploy
docker compose -f ops/deploy/compose.yaml -p rust-blog-private ps
```

The command pulls the digest before replacing the running service. It checks
the container reference and image ID, trusts Caddy's CA only for the smoke
test, verifies health, home, CSS, RSS and an article, and requires a 404 for
`/metrics`. Leave `BLOG_ICP_NUMBER` unset until approval. For a private preview
after approval, export the exact approved number before `make deploy`. The test
checks that the homepage footer links that text to MIIT or omits the link
when the number is blank. Record the result with the commit and digest.
Keep public access disabled until the pre-launch checks in both specs pass.

## Configure the filing number for automatic updates

Both the timer and SSH receiver use the deployment user's
`~/.config/rust-blog/icp-number`. Leave it absent until approval. Before
enabling the new timer code on an existing site, copy any approved number
from the verified release into that file. An absent or empty file hides the
link. Use a single UTF-8 line and replace the file atomically.

The timer applies a change on the next eligible tick, even for a previously
verified commit and digest. Check the footer over private HTTPS. Rollback
uses the previous release's recorded number. After manual recovery, reconcile
the file with the desired number before restarting the timer.

## Pull updates on the private host without inbound SSH

Use this mode for the Flexus preview. Keep `PRIVATE_DEPLOY_ENABLED` unset.
The host polls the public GitHub API and pulls from the private SWR repository
in its verified release record. Only the image and host filing setting update
automatically. Review and install any changes to the host scripts, Compose
or Caddy separately.

1. Start with a successful manual release as root on Ubuntu 24.04. Use
   `/opt/rust-blog-preview` as the project root and keep the existing
   `/root/.local/state/rust-blog-private/releases` file. The project must be
   root-owned with no untrusted writers. Install the reviewed `ops/smoke.py`,
   `ops/deploy/{receive,release,publication,poll}.py`, `swr-login.sh` and both
   unit files from a fixed revision. Retain the verified loopback Compose
   file and Caddyfile. The service has Docker access and runs as root.
2. From the project root use `bash ops/deploy/swr-login.sh` in an interactive
   root console. Enter only the host's SWR pull username and login password,
   separated by one space at the hidden prompt. The helper uses a temporary
   Docker config under `/run` and encrypts it with the systemd host key.
   Root can decrypt it. Never paste the login at a shell prompt. Repeat
   this step to rotate the pull login.
3. Test the service once before enabling the timer.

   ```sh
   install -m 0644 ops/deploy/rust-blog-poll.{service,timer} /etc/systemd/system/
   systemd-analyze verify /etc/systemd/system/rust-blog-poll.{service,timer}
   systemctl daemon-reload
   systemctl start rust-blog-poll.service
   journalctl -u rust-blog-poll.service -n 20 --no-pager
   ```

   Require a verified SHA and digest matching the Actions summary. A waiting
   message means no release was applied. Check that the only published port
   is `127.0.0.1:8443`. Then run `systemctl enable --now rust-blog-poll.timer`
   and check `systemctl list-timers rust-blog-poll.timer`.

The timer checks five minutes after each run. It requires a successful
`publish` job and SWR push step for the current master commit. It trusts the
SWR writer to bind the full commit tag to the tested image. Restrict write
access to CI. The host resolves that tag to a digest and checks master again
before replacing the service. Keep the push step name in sync with
`publication.py`. After an API or registry outage the next tick retries.

Stop automatic updates with `systemctl disable --now rust-blog-poll.timer`
before manual recovery. Wait for any active service run to finish. After
verified rollback, `poll-result` beside `releases` prevents repeated attempts
with the same commit and requested number. A new commit or corrected number
resumes updates. Legacy rejection records block the entire commit. To retry
unchanged inputs after investigating, move `poll-result` aside and start the
service once. Disabling the timer leaves the site running.

## Alternative delivery over SSH

1. Give the deployment user a clean checkout of `master` at `~/rust-blog`
   that already includes `ops/deploy/receive.py`. Verify noninteractive
   read-only access to Git `origin` and pull-only access to SWR as that user.
2. Create `~/.config/rust-blog/repository` with the exact value of
   `SWR_REPOSITORY` on one line. After approval, put the filing number in
   `~/.config/rust-blog/icp-number`. Omit that file to hide the link.
3. The Actions runner must be able to reach the host over SSH on port 22.
   Use a dedicated key and restrict its entry in the user's `authorized_keys`
   to the receiver. Replace the example public key.

   ```text
   restrict,command="cd ~/rust-blog && python3 -B -m ops.deploy.receive" ssh-ed25519 <public-key>
   ```

4. Set the repository variable `PRIVATE_DEPLOY_TARGET` to `user@host` with a
   lowercase hostname or IPv4 address. Set the Actions secrets
   `PRIVATE_DEPLOY_KEY` to the corresponding private key and
   `PRIVATE_DEPLOY_KNOWN_HOSTS` to the independently verified OpenSSH
   host key entry for that host.
5. Set `PRIVATE_DEPLOY_ENABLED=true` while keeping SWR publication enabled.
   Check the next successful `master` push for a verified private HTTPS
   result in the workflow summary. Unset the deployment switch to stop
   future automatic deployments without stopping the running site.

The job runs only after publication returns a digest. It checks the CI
event and current `master` before using SSH. The host checks the repository
and digest format, fast-forwards to the requested commit and checks the
remote tip again after pulling the image. A superseded release stops before
replacing the running services. If a host check fails, inspect the job log
and the checkout before retrying.

## Recover or stop a release

The deployment lock and release history live under
`${XDG_STATE_HOME:-$HOME/.local/state}/rust-blog-private/`. The first line
of `releases` is the verified release and the second is the previous one, if
available. Each line holds the digest reference and, when configured, a tab
and the filing number. A failed replacement returns a failure even after
verified recovery. For manual recovery, set `BLOG_IMAGE` to the working
reference and `BLOG_ICP_NUMBER` to the number from the same line or unset it
if absent. Run `make deploy` again. If rollback itself fails, check the Compose logs
and re-run the last working release before continuing.

To stop the private stack, keep `BLOG_IMAGE` set and run
`docker compose -f ops/deploy/compose.yaml -p rust-blog-private down`.
This retains the CA and release history. Monitor `docker system df` and
remove only unused blog images by their exact references. Docker keeps
older layers until removed. Preserve the current and previous images.
