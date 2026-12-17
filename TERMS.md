# Terms of Service

Last Updated: December 18, 2026

Welcome to ZBR. By adding our bot to your Discord server or using our scripting engine, you agree to these Terms of Service.

## 1. Description of Service
ZBR is a scripting engine and Discord bot framework that allows users to create custom automation and functionality using a specialized scripting language. The service includes the bot, its runtime environment, and associated command-loading capabilities.

## 2. Bot Permissions and Usage
By inviting ZBR to your server, you acknowledge and grant the bot permissions to:
- **Read and Send Messages**: Necessary for trigger detection and response.
- **Moderate Members**: Including kicking, banning, and timing out users (via `Zkick`, `Zban`, `Ztimeout`).
- **Manage Roles**: Creating, deleting, and assigning roles (via `ZcreateRole`, `ZroleGrant`).
- **Manage Channels**: Creating and modifying channels (via `ZcreateChannel`, `ZmodifyChannel`).
- **Manage Server**: Server-wide modifications including lockdown, welcome screen, and server settings (via `ZserverModify`, `ZserverLockdown`, `ZeditWelcomeScreen`).
- **Manage Automod**: Creating, editing, and deleting automod rules (via `ZautomodRuleCreate`, `ZautomodRuleEdit`, `ZautomodRuleDelete`).
- **Manage Webhooks**: Creating and deleting webhooks for advanced notifications.
- **Manage Voice**: Controlling stage channel voice states, including suppressing and allowing speakers (via `ZvoiceSuppress`, `ZvoiceRequestToSpeak`).
- **Manage Soundboard**: Uploading, editing, and deleting soundboard sounds (via `ZsoundboardCreate`, `ZsoundboardEdit`, `ZsoundboardDelete`).
- **Manage Polls**: Creating and ending polls (via `ZpollCreate`, `ZpollEnd`).
- **Manage Events**: Creating, editing and ending scheduled events (via `ZcreateEvent`, `ZeditEvent`, `ZeventUpdateStatus`).
- **Manage Onboarding**: Changing the onboarding mode and whether it is enabled (via `ZonboardingSetMode`, `ZonboardingSetEnabled`).
- **Run Scheduled Tasks**: Running scripts on a timer without a user message, and sending messages to the chosen channel (via `ZscheduleCron`, `ZscheduleEvery`, `ZscheduleOnce`).
- **Interact with Components**: Handling buttons, select menus, and modals, including Components V2 messages (via `ZmessageV2`, `ZsendV2`, `ZeditV2`).

## 3. User Conduct
You agree not to use ZBR for:
- Any illegal activities or to violate any local, state, or international laws.
- Spamming, harassment, or spreading malicious software.
- Bypassing Discord's own Terms of Service or Developer Policy.
- Making excessive or abusive external HTTP requests using our scripting functions.
- Creating automod rules that discriminate against protected groups or violate Discord's community guidelines.
- Uploading prohibited content via sticker or soundboard functions.

## 4. Scripting Responsibilities
As ZBR is a scripting engine, the functionality of the bot is determined by the scripts provided by the user/admin. We are not responsible for:
- The content or consequences of scripts executed by the engine.
- Data loss or server damage resulting from poorly written or malicious scripts.
- Unexpected bot behavior due to script logic.
- The content of files uploaded via sticker or soundboard functions.
- The configuration or enforcement of automod rules created through the engine.
- Scheduled tasks that keep running, send messages or change the server while nobody is watching. Cancel schedules you no longer need with `ZscheduleCancel`.
- The accuracy or content of text produced by the AI functions.

## 5. External Communications
ZBR scripts have the capability to make external HTTP requests (`ZhttpGet`, `ZhttpPost`, etc.). The engine includes built-in SSRF protection that blocks requests to private, reserved, or known-dangerous IP addresses. You remain responsible for ensuring that your requests comply with the terms of the receiving services and do not transmit sensitive data insecurely.

The AI functions (`Zai`, `ZaiClassify`, `ZimageAnalyze` and related functions) send your input to Google's Gemini API using an API key you provide. You are responsible for that key, its costs and for following Google's terms.

## 6. Limitation of Liability
ZBR is provided "as is" and "as available" without any warranties. In no event shall the developers be liable for any damages arising out of the use or inability to use the service.

## 7. Termination
We reserve the right to terminate access to the service for any user or server that violates these terms or Discord's policies.

## 8. Changes to Terms
We may update these terms from time to time. Continued use of the service after changes constitutes acceptance of the new terms.
