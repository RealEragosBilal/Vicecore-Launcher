# VICECORE Telemetry and Privacy

## Consent

Telemetry is off by default. During first-run setup, Step 5 asks whether the user agrees to share game and hardware analytics. Choosing No prevents telemetry reports from being created or uploaded. The choice can be changed at any time in the SETUP tab.

When enabled, the launcher creates one report after a game session started by the launcher has ended. The launcher must remain running to detect the end of the session.

## What is included

The launcher does not upload the runtime log. It reads the local log and extracts only a limited allowlist:

- Session duration and VICECORE process exit code
- VICECORE build/version and console profile
- Selected VICECORE rendering options (DLSS mode, frame generation, RT, resolution and frame-generation type)
- CPU model, logical processor count, Windows edition/version and Windows-visible system memory
- GPU model, dedicated GPU memory, DirectX shader model, GPU driver and Streamline SDK version
- DLSS Frame Generation present counts, plus runtime warning/error counts

Only these extracted values are placed in the report. Raw logs and arbitrary log lines are never attached.

## What is not included

The report does not include raw logs, game saves, screenshots, game content, Windows usernames, computer names, full file paths, IP addresses, process command lines, access tokens, or arbitrary environment variables.

GitHub may still process normal connection metadata (such as the connecting IP address) when receiving an issue, as described by GitHub's own privacy terms. That metadata is not placed in the telemetry report.

## Destination and access

Reports are created as GitHub Issues in the private repository:

RealEragosBilal/ViceCore-Telemetry

Only the repository owner and people explicitly granted repository access can view those reports. Uploading requires GitHub CLI (gh) to be installed, authenticated, and authorized to create issues in that private repository. No GitHub token is embedded in VICECORE.

This currently supports authorized developer/test machines. It does not provide a public intake service for arbitrary users who do not have access to the private repository.

## Upload failures and local reports

If GitHub CLI is missing, authentication fails, or the account lacks access, the sanitized report is saved locally under:

%LOCALAPPDATA%\vicecore\analytics

The original runtime log remains local and is not copied into that folder.

## Changing or withdrawing consent

Set Step 5 to No, do not share in the launcher's SETUP tab. No reports will be uploaded for subsequent sessions. Previously uploaded issues remain in the private telemetry repository and can be deleted by its owner.

