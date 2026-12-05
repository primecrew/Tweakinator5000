# Installing Windows 11 with a local account

Windows 11 still supports local accounts. What has changed is the setup screens (OOBE): they push a Microsoft account, and Microsoft has been closing in-setup shortcuts.

This is the situation as of **December 2026**. Which method works depends on the build on your install media (around 26100 is 24H2, around 26200 is 25H2), not on Home vs Pro.

The same article is in the app under **Help > Installing Windows 11 with a local account**. After Windows is installed, use [Keep this a local account](keep-local-account.md) so Settings cannot switch the sign-in later. Tweakinator 5000 cannot change setup that has already finished, and it cannot invent a local account during OOBE.

## The reliable way: Rufus

If you are making a USB installer, this is the primary route.

1. Download the Windows 11 ISO from Microsoft and the current [Rufus](https://rufus.ie/) (a small, free USB writer).
2. In Rufus, select the USB drive and the ISO, then click **Start**.
3. In the Windows User Experience dialog, tick both **Remove requirement for an online Microsoft account** and **Create a local account with username**, and type the name you want.
4. Boot from the USB drive and install as usual. Setup should land on the desktop with that local account.

The second box matters on current builds. The first option alone mainly turns on the old offline path, which newer ISOs block more often. With the user name filled in, Rufus writes a small answer file (`autounattend.xml`) on the stick so setup creates the account and does not ask. Rufus may not set a password; after the first sign-in, use **Settings > Accounts > Sign-in options** to set one.

You can also place an `autounattend.xml` answer file on the install USB yourself (that is what Rufus writes). That is useful for VMs or repeating the same install.

## Windows 11 Pro, already in setup

On Pro, Enterprise and Education, **Set up for work or school > Sign-in options > Domain join instead** still creates a local account. This does not apply to Home.

## Methods Microsoft has removed or blocked

Do not expect these on a current ISO:

- The old Shift+F10 command `OOBE\BYPASSNRO` (the bypassnro script) was removed from Windows 11 in 2025.
- `start ms-cxh:localonly`, which opened a local-user dialog for a while after that, is blocked on current builds. Microsoft announced the removal of “known mechanisms for creating a local account” in OOBE; on those builds the command just restarts setup.
- Setting the BypassNRO registry value by hand and rebooting offline has been reported to still work on some 26120 / 26220 builds, but Microsoft has said it intends to remove these bypasses. Do not rely on it for a current ISO.

## Already installed with a Microsoft account

Use **Settings > Accounts > Your info > Sign in with a local account instead**, then Apply **Keep this a local account** in Tweakinator 5000 so Settings cannot switch it back. The card lists whether this account is local or linked. See [Keep this a local account](keep-local-account.md).
