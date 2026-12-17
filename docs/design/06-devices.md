# Your devices

A Jami account lives on several devices (D-18). Copper uses Jami's linking and adds a
"you" group in Contacts.

- **Linking** (daemon 2025+, `jami-auth`): the new device creates an account with
  `Account.archiveURL = jami-auth`; `DeviceAuthStateChanged` brings the token
  (`jami-auth://<id>/<pin>`, shown as text and QR). The old device calls `addDevice`
  with it; `AddDeviceStateChanged` reports CONNECTING, then AUTHENTICATING with the new
  device's address, and `confirmAddDevice` sends the archive. The new device answers its
  own AUTHENTICATING with `provideAccountAuthentication` (empty for accounts without a
  password) and ends with DONE (error empty on success; else the empty account is
  removed). `copper link` / `copper link-device` do the same from a shell; the latter
  confirms without asking.
- **The username of a linked account** is not in its details at first: once
  registered, Copper takes `Account.registeredName` from the volatile details or asks the
  name server (`lookupAddress` of our own URI) and keeps the answer, so it never offers
  to choose a username the account already has (fixed in 0.4.3; before, "choose a
  username" showed and registering another name would have failed on the name server).
- **A linked account learns things late:** this device's id is in the *volatile*
  details (`Account.deviceID`), the name may be only in `profile.vcf`. Copper re-reads
  them when the account registers (`refresh_identity`) and never writes a profile from
  an empty name.
- **Presence between your devices:** the presence wire carries `dev`; Copper sends it to
  its own URI (all our devices get account messages sent to it) every 4 minutes and on a
  change, whatever "invisible" says. Old Copper versions ignore the field.
- **Our own profile between devices** (`copper-jami/src/own_profile.rs`, 0.6.0-dev.12):
  libjami takes another device's copy when its file is newer on disk, and a received copy
  is written with a fresh date, so an old picture travelled back as the newest. Copper's
  edits (`updateProfile` through `update_profile`/`set_avatar`) add `X-COPPER-EDITED:<s>`
  to the vCard as libjami's `ProfileReceived` arrives, before it sends the profile on;
  each accepted copy is kept as `<account>/copper-profile.vcf`. A received copy of our
  own profile (`profile.vcf` links to it) with an older time, or none, is replaced by the
  kept one and sent again. Another Jami client's edit (no time) loses against Copper's.
- **Delivery:** nothing of Copper's own. Jami announces a new commit to our other devices
  first; a contact syncs from any member device it reaches. Tested in the nest: sender
  offline, contact back later, the second device delivered within 10 s.
- **Accounts (J8, first part):** the daemon keeps every account enabled; Copper shows one
  (`quick.toml` `account`, else the first). Switching closes the view (refused during a
  call), tells contacts we left, and opens the other. "Other account" goes back to the
  welcome screen remembering the accounts there were: the new one is the one not among
  them. Removing calls `removeAccount` (local only; other devices keep the account, and
  this device stays in their list until revoked).
