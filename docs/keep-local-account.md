# Keep this a local account

Tweakinator 5000 can stop Settings from adding a Microsoft account or switching a local Windows sign-in to one. The card is on the **Privacy & Clutter** tab, it is on by default (included in **Apply all**), and it works on Windows 10 and Windows 11.

In the app, open **Help > Keep this a local account**. This page is the same guidance, for reading on GitHub.

## What it sets

The official policy **Accounts: Block Microsoft accounts**, set to **Users can’t add Microsoft accounts**:

```
HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System
  NoConnectedUser = 1  (DWORD)
```

It does **not** use value `3` (**Users can’t add or log on with Microsoft accounts**). That stricter option would also stop existing Microsoft accounts signing in to Windows, and this app never writes it.

Verify checks that the value is `1`. Revert restores the original recorded the first time Apply wrote it. If the value was not there before, Revert deletes it. No restart is required.

Microsoft documents this policy for Windows 10 and Windows 11. See [Accounts: Block Microsoft accounts](https://learn.microsoft.com/en-us/windows/security/threat-protection/security-policy-settings/accounts-block-microsoft-accounts).

## What this blocks

- **Settings > Accounts > Your info > Sign in with a Microsoft account instead** (converting this Windows sign-in).
- Using Settings to add a new Microsoft account for single sign-on, or to connect a local or domain account to a Microsoft account.

## What this does not block

- Accounts already linked to a Microsoft account can still sign in to Windows and still appear on the sign-in screen.
- Signing in to an app with a Microsoft account: the Microsoft Store, Xbox, OneDrive, Mail, Office and similar can still use a per-app (“this app only”) sign-in. Those sign-ins are not the same as converting the Windows account.
- Work or school accounts (Microsoft Entra ID / Azure AD) are a different path; this policy is about Microsoft accounts.

## If this account is already linked

The policy does not convert a Microsoft-linked sign-in back to a local account. Use **Settings > Accounts > Your info > Sign in with a local account instead**, create a user name and password, then sign in with that local account. After that, Apply this tweak so Settings cannot switch it again.

For a clean Windows 11 install that never uses a Microsoft account, see [Installing Windows 11 with a local account](install-windows-11-local-account.md).

## The account list on the card

The card lists the user accounts on this PC and whether each one is a local account, is linked to a Microsoft account, or looks like a work or school account. That check is read-only.

- The app never reads the SAM database.
- It looks at `ProfileList`, the logon domain from `LookupAccountSid` (`MicrosoftAccount`, `AzureAD`, or this PC), `GetUserNameEx` for the account this app runs as, and the IdentityStore / IdentityCRL caches when they are present.
- A linked email is shown only for the account this app is running as, and only on this card. It is not written to the log.

Built-in accounts such as Guest, DefaultAccount and WDAGUtilityAccount are omitted.

## PowerShell kit

```powershell
# Apply only this tweak
.\Apply-All-Tweaks.ps1 -LocalAccount

# Or run the script directly (elevated)
.\scripts\Set-LocalAccountOnly.ps1

# Verify (read-only; walks the shared manifest, including this value)
.\Verify-Tweaks.ps1

# Revert only this tweak
.\Revert-Tweaks.ps1 -LocalAccount
```

## Risks

Low. This is the official “Users can’t add Microsoft accounts” setting, not the stricter option that blocks sign-in with existing Microsoft accounts. You can still use Microsoft apps with a per-app sign-in.
