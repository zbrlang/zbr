# Changelog

All notable changes to the ZBR project are documented here and in the [changelog](https://zbrlang.org/docs/changelog) website.

## v1.14.0 - Variable Math, Monetization & Schedule Tools

This release adds 23 functions for safer variable updates, purchases and schedules.

### New Functions

- **Safe counters**: `ZincrVar`, `ZdecrVar`, `ZincrUserVar` and `ZdecrUserVar` change a number in one step, so two commands running at once cannot overwrite each other. `ZtransferVar{name;fromID;toID;amount}` moves an amount between two users and fails if the sender has too little.
- **Variable tools**: `ZcopyVar`, `ZrenameVar`, `ZswapVars`, `ZuserVarList`, `ZserverVarList`, `ZuserVarCount` and `ZvarExpire{name;duration;scope?;userID?}`, which deletes a variable after a duration.
- **Monetization**: `ZentitlementList`, `ZsubscriptionStatus`, `ZskuName`, `ZcreateTestEntitlement`, `ZdeleteTestEntitlement`, `ZconsumeEntitlement` and `ZpremiumButton`, which adds a purchase button.
- **Schedules**: `ZscheduleCount`, `ZscheduleInfo`, `ZscheduleRunNow` and `ZscheduleReschedule`.

## v1.13.0 - Flow Control, HTTP, Colors & Embed Tools

This release adds 53 functions: loops with break and continue, a switch, HTTP request options, color tools, embed JSON and AI helpers.

### New Functions

- **Flow**: `Zswitch{value;case;result;...;default?}` picks a result and only runs the one that matches. `ZforRange{start;end;code}` and `ZwhileLoop{condition;code;max?}` are new loops, and `ZbreakLoop` and `ZcontinueLoop` now work in every loop, including `Zrepeat`, `ZforSplit` and `ZforJson`.
- **Checks**: `Zcoalesce`, `ZisEmpty`, `ZisEmail` and `ZisSnowflake`.
- **Message words**: `Zarg{index}`, `ZargsFrom{index}` and `ZlastArg` read the words after the command. `ZcommandPrefix` returns the trigger that started it.
- **HTTP**: `ZhttpQuery`, `ZhttpFormField`, `ZhttpBasicAuth`, `ZhttpBearer`, `ZhttpTimeout{seconds}` and `ZhttpRetry{count}` set up the next request. `ZhttpBody`, `ZhttpGetAllHeaders` and `ZhttpLatency` read the last response.
- **Colors**: `ZhexToInt`, `ZintToHex`, `ZhslToRgb`, `ZrgbToHsl`, `ZcolorBlend`, `ZcolorLighten`, `ZcolorDarken`, `ZcolorContrast`, `ZisLightColor` and `ZcolorName`.
- **Utility**: `Zcrc32`, `Zsha1`, `Zsha512`, `Znanoid`, `ZrandomHex`, `ZrandomPassword{length?;symbols?}`, `ZprogressBar{current;max;length?;filled?;empty?}`, `ZparsePermissions` and `ZfindGuild`.
- **Embeds**: `ZembedToJson` and `ZembedFromJson` move an embed in and out of JSON. `ZclearEmbed`, `ZeditField`, `ZremoveField`, `ZembedFieldCount` and `ZembedLength` manage fields and size.
- **AI**: `ZaiSummarize`, `ZaiTranslate`, `ZaiRewrite`, `ZaiSentiment` and `ZaiModerate` use your Gemini API key.

## v1.12.0 - JSON, Math & Time Helpers

This release adds 69 functions for working with JSON arrays, doing maths and handling dates and times.

### New Functions

- **JSON arrays**: `ZjsonArrayFilter{field;operator;value;key;...}`, `ZjsonArrayFind`, `ZjsonArrayFindIndex`, `ZjsonArrayUpdate`, `ZjsonArrayUpsert` and `ZjsonArrayRemove` work on arrays of objects. `ZjsonArraySlice`, `ZjsonArrayChunk`, `ZjsonArrayFlatten`, `ZjsonArrayInsert`, `ZjsonArrayShuffle`, `ZjsonArrayContains`, `ZjsonArrayRandom`, `ZjsonArrayMin`, `ZjsonArrayMax` and `ZjsonArraySum` cover the rest.
- **JSON objects**: `ZjsonKeys`, `ZjsonValues`, `ZjsonLength`, `ZjsonType`, `ZjsonValidate{text}` and `ZjsonQuery{path}`, which reads paths like `users[0].name`.
- **Statistics**: `Zaverage`, `Zmedian`, `Zvariance` and `Zstddev` take any number of values.
- **Trigonometry and logs**: `Zsine`, `Zcosine` and `Ztangent` accept radians or degrees. `Zdegrees`, `Zradians`, `Zexp`, `Zlog10`, `Zlogarithm{number;base?}` and `ZmathConstant{name;decimals?}` for pi, e, tau, phi and sqrt2.
- **Numbers**: `Zsign`, `Zfibonacci`, `ZisPrime`, `ZdigitSum`, `Zcombinations`, `Zpermutations`, `Zdistance2D`, `ZmapRange`, `ZrandomNormal`, `ZtoBinary`, `ZfromBinary`, `ZformatExponential`, `ZnumberToWords` and `ZcurrencyFormat{number;symbol?;decimals?}`.
- **Units**: `ZunitConvert{value;from;to}` converts length, mass, volume, time, speed, data and temperature.
- **Time maths**: `ZaddTime` and `ZsubtractTime` take durations like `1h30m`. `ZparseDuration{duration;unit?}` understands `2 days` and `3:50`. `ZparseDate{date;format?;timezone?}` turns text into a timestamp.
- **Time of day**: `ZstartOfDay`, `ZendOfDay`, `ZstartOfWeek`, `ZtimezoneConvert{datetime;from;to;format?}`, `ZtimezoneOffset`, `ZdaysInMonth`, `ZisLeapYear`, `ZisWeekend`, `ZcalendarWeek` and `Zweekday`.
- **Discord time**: `ZdiscordTimestamp{timestamp;style?}` makes the `<t:...>` text that shows in each reader's own time zone. `ZcountdownText`, `ZtimeUntil`, `ZageFrom` and `ZtoOrdinal` format what is left.

## v1.11.0 - Text & List Helpers, Leaderboards & Activities

This release adds 68 functions: 47 text helpers, 15 list helpers, and new functions for leaderboards, activities, entitlements and JSON.

### New Functions

- **Leaderboards**: `Zleaderboard{varName;limit?;guildID?}` returns the top users for a user variable as a JSON array of `rank`, `userID` and `value`. `ZuserRank{varName;userID?;guildID?}` returns a user's place, or 0 if they have no numeric value. Both only count numeric values, and the limit goes up to 100.
- **Activities**: `ZuserActivity{userID?;field?}` returns what a user is playing, watching or listening to. Fields are `name`, `type`, `details`, `state` and `url`. Custom statuses are still read with `ZuserStatus`.
- **Monetization**: `ZhasEntitlement{userID?;skuID?}` returns whether a user has an active purchase or subscription for the bot, optionally for one SKU.
- **JSON**: `ZjsonArrayUnique{key;...}` removes duplicate values from an array, keeping the first of each.
- **Checks**: `ZisAlpha`, `ZisNumeric`, `ZisUpper`, `ZisLower`, `ZisPalindrome`, `ZisUUID` and `ZisValidURL{text;requireHTTPS?}` return `true` or `false`. `ZcontainsAny` and `ZcontainsAll` look for several words at once, ignoring capitals.
- **Changing text**: `Zcapitalize`, `ZswapCase`, `ZleetSpeak`, `Zzalgo`, `Zrot13`, `ZremoveAccents`, `ZremoveEmojis`, `ZletterEmojis`, `Zslugify{text;separator?}`, `ZwrapText{text;width}`, `ZcenterText{text;width;fill?}` and `ZtruncateWords{text;count;suffix?}`.
- **Discord text**: `ZescapeMarkdown`, `ZstripMarkdown`, `Zmention{id;type?}`, `ZextractID`, `ZparseEmoji` and `ZjumpLink{guildID;channelID;messageID}`.
- **Finding things**: `ZextractURLs`, `ZcountURLs`, `ZfindNumbers`, `ZtextBetween{text;start;end}`, `ZnthWord{text;n}`, `ZcountOccurrences`, `ZvowelCount`, `Zsentences` and `Zacronym`.
- **Comparing**: `Zlevenshtein{first;second}` returns the edit distance and `Zsimilarity{first;second}` returns a score from 0 to 100.
- **Encoding**: `ZurlEncode`, `ZurlDecode`, `ZhtmlEscape`, `ZhtmlUnescape`, `ZescapeRegex`, `ZtextToBinary`, `ZbinaryToText`, `Zmorse` and `ZfromMorse`.
- **Hashing**: `Zhash{algorithm;text;key?}` supports `md5`, `sha256`, `sha384` and `sha512`, and returns an HMAC when a key is given.
- **Lists**: `ZlistSort{list;separator?;order?}`, `ZlistUnique`, `ZlistSlice{list;start;end?;separator?}`, `ZlistChunk`, `ZlistInsert`, `ZlistRemove`, `ZlistContains`, `ZlistIndexOf`, `ZlistSample`, `ZlistDifference`, `ZlistIntersection`, `ZlistSum`, `ZlistAverage`, `ZlistMin` and `ZlistMax`. The separator is a comma unless you pass another one.

### Improvements

- The README now lists Components V2, scheduling and the newer functions, shows the real function count, and explains `zbr --validate`.
- The release workflow no longer cancels the other builds when one platform fails to upload.

## v1.10.0 - Components V2, Scheduling & New Triggers

This release adds Components V2 messages, scheduled tasks and 22 new triggers. It also adds a command validator, a run-time limit and many fixes.

### New Functions

- **Components V2**: build a message from containers, sections, text, images and buttons. Components nest inside each other.
  - `ZmessageV2{component;...}` makes the reply a Components V2 message. It cannot be combined with normal text, embeds, `ZaddButton` or select menus.
  - `Zcontainer{color;component;...}`, `Zsection{text;...;accessory}`, `ZtextDisplay{content}`, `Zseparator{divider?;spacing?}`, `ZthumbnailV2{url;description?;spoiler?}`, `ZmediaGallery{item;...}`, `ZmediaItem{url;description?;spoiler?}`, `ZactionRow{button;...}` and `ZbuttonV2{customID;label?;style?;disabled?;emoji?}`.
  - Select menus: `ZselectV2{customID;placeholder?;minValues?;maxValues?;disabled?;option;...}` with `ZselectOptionV2{label;value;description?;default?;emoji?}`, plus `ZuserSelectV2`, `ZroleSelectV2` and `ZmentionableSelectV2`. A `ZactionRow` holds either up to 5 buttons or one select menu.
  - `ZsendV2{channelID;returnID;component;...}` and `ZeditV2{channelID;messageID;component;...}` send and edit a Components V2 message in any channel of the server.
  - Messages are limited to 40 components and 4000 characters of text, and a Components V2 message cannot be turned back into a normal one.
- **Scheduling**: run code later or on repeat. Each schedule runs the new `onSchedule` event and is saved in the database, so it survives restarts.
  - `ZscheduleCron{name;cron;channelID?}` runs on a cron pattern such as `0 9 * * *`, in the current timezone.
  - `ZscheduleEvery{name;duration;channelID?}` repeats on an interval. The shortest interval is 1 minute.
  - `ZscheduleOnce{name;time;channelID?}` runs once, after a duration or at a Unix timestamp.
  - `ZscheduleCancel{name}`, `ZscheduleExists{name}`, `ZscheduleList{separator?}`, `ZscheduleNext{name;format?}` and `ZscheduleName`.
  - `ZschedulePause{name}`, `ZscheduleResume{name}` and `ZscheduleData{name?}`. Every schedule can carry up to 1000 characters of data as its last argument, which `onSchedule` reads with `ZscheduleData`.
  - A server can have 25 schedules. Runs missed while the bot was offline are skipped.

### New Triggers

- `onSchedule`
- **Monetization**: `onEntitlementCreate`, `onEntitlementUpdate`, `onEntitlementDelete`
- **Presence**: `onPresenceUpdate`
- **Invites**: `onInviteCreate`, `onInviteDelete`
- **Emojis and stickers**: `onEmojiCreate`, `onEmojiUpdate`, `onEmojiDelete`, `onStickerUpdate`
- **Scheduled events**: `onScheduledEventCreate`, `onScheduledEventUpdate`, `onScheduledEventDelete`, `onScheduledEventUserAdd`, `onScheduledEventUserRemove`
- **Moderation**: `onMemberTimeout`, `onMemberTimeoutRemove`, `onMessageBulkDelete`, `onReactionClear`
- **Other**: `onWebhookUpdate`, `onTypingStart`
- The bot now asks Discord for the invites, emojis and stickers, scheduled events, webhooks and typing intents. None of them need to be switched on in the developer portal.

### Improvements

- `zbr --validate` now checks every command for unknown functions and wrong argument counts, and suggests the closest function name. It also notes plain words such as `ping` that look like functions and need a `Z` to run.
- An unknown function in a running command now suggests the closest name, such as `Zusernmae - Unknown function. Did you mean Zusername?`.
- A function that fails unexpectedly now shows `failed unexpectedly, check its arguments` in Discord and logs one line to the console.
- A command that runs for more than 30 seconds is stopped with an error on Discord.
- The engine source is formatted with `cargo fmt`, and the build no longer has compiler warnings.
- Select menu options made with `ZaddSelectMenuOption` now show their emoji.
- `ZeventInvite`, `ZeventUpdateStatus`, `ZeventCover`, `ZonboardingSetMode`, `ZonboardingSetEnabled`, `ZpollExpiration`, `ZpollAnswerDetails`, `Ztype` and `ZmessageSnapshot` were placeholders that returned fixed or empty answers. They now do what their docs say. `ZpollExpiration` and `ZpollAnswerDetails` take an optional channel ID as their last argument.

### Bug Fixes

- Fixed ID arguments of `0` crashing about 40 functions, such as `ZserverName{0}`. IDs are now built in one safe place.
- Fixed `ZroleName`, `ZroleColor`, `ZroleExists`, `ZrolePerms`, `ZrolePosition`, `ZisHoisted` and `ZisMentionable` crashing when used without a role ID in a DM.
- Fixed `ZtimeFormat`, `ZcreationDate` and `ZuserJoined` crashing on an invalid time format such as `%`.
- Fixed `ZhexToRgb`, `ZhexToHsl` and `ZcolorInvert` crashing on non-English characters.
- Fixed `ZpollCreate`, `ZcreateEvent` and `ZeditEvent` crashing on very large numbers.
- Fixed `ZserverSplash` and `ZserverDiscoverySplash` not running. They were registered as `ZguildSplash` and `ZguildDiscoverySplash`.
- Fixed the `ZautomodRuleUpdate` alias not running.
- Fixed spam and raid tracking records never being deleted. They are now removed after 24 hours.

### Database

- Added `schedules` table, used by the `Zschedule` functions.

## v1.9.1 - Parser & Function Fixes

A bug fix release for the engine.

### Breaking

- Functions must now be written with their `Z` prefix. A bare word such as `username` or `ping` is now plain text.

### Parser

- Ordinary words are no longer run as functions, so "shopping today" stays as written.
- Accented letters, emoji and other non-English text no longer crash the engine or cut off the text around a function.
- `\Z`, `\{`, `\}` and `\;` now work inside function arguments.
- Links such as `https://example.com` are no longer cut off as comments.
- Fixed `ZuserLocale`, `ZmessageLink` and `ZfetchInvite`, which could not run.

### Functions

- Invalid input, such as an ID of `0`, now returns an error instead of crashing.
- `ZrepeatText`, `Zpad`, `ZpadLeft`, `ZpadRight` and `ZreplaceText` are limited to 100,000 characters, so they can no longer run the bot out of memory.
- `ZreplaceText` no longer loops over its own replacements.
- Fixed crashes in `ZroleGrant`, `ZmodifyRolePerms`, `ZeditChannelPerms`, `Zclamp`, `Zpercent`, `ZtimeFormat` and `ZspliceText`.
- `Zgcd`, `Zlcm`, `ZtimeDiff` and `ZrelativeTime` handle very large numbers safely.
- `Zcalculate` rejects overly long expressions.

## v1.9.0 - The Web Revamp

This release is a full redesign of everything around ZBR on the web: the website, the documentation, the webapp and the server that runs your bots, along with a long list of fixes. The language itself is unchanged, so your `.zbr` files work as before.

### Website

#### A new look
- Black and white throughout, with square edges, hard borders and offset shadows.
- A new set of fonts: Unbounded for headings, Inter for the interface, Space Grotesk for text and Instrument Serif for intro lines.
- Every page opens with its name built out of particles that move aside when you hover over them.
- A custom cursor, a loading screen and animations that follow your scrolling. Motion is turned off if your system asks for reduced motion.

#### Homepage
- Rebuilt from scratch, with a live demo, features, quick start, engine, functions, triggers, editors and FAQ sections.
- A playground that lets you try ZBR code in the browser.
- A navigation bar that jumps between sections.

#### Other pages
- Redesigned the API, Extensions, Support Bot, Contact, Privacy and Terms pages.
- Added a custom 404 page and a new footer.

### Documentation

- Replaced Nextra with our own docs pages, kept quiet and simple for long reading.
- New search across every function and trigger.
- A sidebar and an "On this page" list that stay in view, with the current section highlighted as you scroll.
- Copy buttons on code blocks, a light and dark switch and a link back to the main site.
- Pages are now plain markdown. `scripts/generate-docs.mjs` still generates the function and trigger pages.

### Webapp

#### Redesign
- Every screen has been redesigned, including login, with a layout built for long sessions.
- A top bar with breadcrumbs, a bot switcher and a way back from every page.
- Search with `Ctrl+K` to jump to any page, bot or command.

#### New features
- **Bot overview**: running state, time left, counts, a setup checklist, recent commands and an invite link.
- **Command templates**: Ping, Greeting, Dice roll, Embed, Slash command and Welcome message.
- **Function browser**: search every function beside the editor and click to insert it.
- **Commands**: duplicate, import `.zbr` files and download them.
- **Variables**: copy the code that reads a variable, and export all of them as JSON.
- **Projects**: import a project ZIP into an existing bot.
- A new 404 page and dashboard footer.

### API

- Endpoints are served at `api.zbrlang.org/<endpoint>`.
- `api.zbrlang.org` and `zbrlang.org/api` both show the API page.

### Fixes

#### Running bots
- A bot that crashes on startup now shows the reason, and no longer stays marked as running or blocks you from starting another.
- Restarting a bot no longer inherits the previous run's two hour timer.
- Deleting a running bot now stops it.
- Saving the status page no longer resets the running state.

#### Commands and variables
- Two variables with the same name can no longer stop a bot from starting.
- Commands with the same name no longer overwrite each other.
- Editing or deleting something that no longer exists now gives a clear error and keeps counts correct.

#### Project import
- Slash command options and scope are kept.
- Importing twice no longer duplicates variables.
- Broken or oversized ZIP files are rejected with a clear message.

### Security

- Stricter input checks in the webapp and the server.
- Better handling of tokens and server secrets.
- The server no longer runs as root.

## v1.8.6 - Regex Capture & Event Triggers

This release adds 3 regex functions for working with capture groups, plus 13 new triggers for audit logs, threads, stages, polls, and automod.

### New Functions

- **`ZregexCapture{text;pattern;index}`**: Returns a capture group from the first match. Index `0` is the whole match, `1` and above are capture groups.
- **`ZregexGroups{text;pattern}`**: Returns every capture group of the first match, joined by newlines.
- **`ZregexAll{text;pattern}`**: Returns every match of the pattern, joined by newlines.

These add capture group support, which `ZregexMatch`, `ZregexReplace`, and `Zextract` could not provide.

### Events

- Added new triggers: `onAuditLogEntry`, `onThreadCreate`, `onThreadUpdate`, `onThreadDelete`, `onStageInstanceCreate`, `onStageInstanceUpdate`, `onStageInstanceDelete`, `onPollVoteAdd`, `onPollVoteRemove`, `onAutomodRuleCreate`, `onAutomodRuleUpdate`, `onAutomodRuleDelete`, `onAutomodAction`.
- Trigger-specific data is read with `Zoption{key}`.
- Added the `AUTO_MODERATION_CONFIGURATION`, `AUTO_MODERATION_EXECUTION`, and `GUILD_MESSAGE_POLLS` intents. Additive, no configuration needed.

## v1.8.5 - Distribution Simplification

This release reverts the experimental distribution changes introduced in v1.8.4, returning ZBR to its simpler NPM/Bun and manual download distribution model.

### Distribution

* **NPM/Bun**: Retained NPM and Bun as the primary installation methods.
* **Manual Downloads**: Retained direct binary downloads for users who prefer manual installation.
* **Removed Experimental Support**: Removed Homebrew, AUR, Winget, Scoop, and shell installer distribution.

### Infrastructure & Documentation

* **CI/CD**: Simplified the release pipeline to focus on core NPM publishing and binary releases.
* **Documentation**: Updated installation documentation to reflect the reverted distribution methods.


## v1.8.4 - Multi-Channel Distribution & Automated CI/CD

This release introduces comprehensive multi-channel distribution support for the ZBR CLI, along with fully automated CI/CD pipeline integration.

### Distribution Channels

- **Homebrew (macOS/Linux)**: Added support for installation via Homebrew tap (`brew install zbrlang/tap/zbr`).
- **Scoop (Windows)**: Added support for installation via Scoop bucket (`scoop bucket add zbrlang ...`).
- **AUR (Arch Linux)**: Added support for installation via the Arch User Repository (`yay -S zbr`).
- **Winget (Windows)**: Added support for installation via the Windows Package Manager (`winget install zbrlang.zbr`).
- **Shell Installer**: Introduced a native shell installer (`curl -sSfL https://install.zbrlang.org | sh`) for Linux and macOS.

### Infrastructure & Automation

- **Automated CI/CD Pipeline**: Enhanced the `release.yml` GitHub Actions workflow to automatically build, calculate binary hashes, update manifests, and deploy to Homebrew, Scoop, AUR, and Winget repositories upon new releases.
- **Subdomain Redirection**: Updated website `middleware.ts` to support automated redirects for `homebrew.`, `scoop.`, `aur.`, `winget.`, `install.`, and `packages.` subdomains to their respective GitHub repositories or download assets.
- **Documentation**: Centralized all installation instructions into a new, comprehensive guide and standardized across `DOWNLOADS.md` and website documentation (`installation.mdx`).
- **NPM/Bun Optimization**: Refined NPM packaging and documented support for Bun installation.

## v1.8.3 - Discord API Feature Expansion

This release adds 7 new Discord API-based functions for Events, Polls, and Onboarding management.

### New Functions

- **`ZeventInvite{eventID}`**: Returns a shareable invite URL for the scheduled event.
- **`ZeventUpdateStatus{eventID;status}`**: Updates the status of a scheduled event.
- **`ZeventCover{eventID;imageURL?}`**: Gets or sets the cover image URL for a scheduled event.
- **`ZpollAnswerDetails{pollID;answerID}`**: Returns JSON with answer text, emoji, and vote count for a specific answer in a poll.
- **`ZpollExpiration{pollID;endTime?}`**: Gets or sets the poll's end timestamp.
- **`ZonboardingSetMode{mode}`**: Sets the onboarding mode for the guild.
- **`ZonboardingSetEnabled{enabled}`**: Enables or disables guild onboarding.

### API Expansion

- Added base function stubs for Event management (invite generation, status updates, and cover management).
- Added base function stubs for Poll interaction (answer details and expiration settings).
- Added base function stubs for Guild Onboarding configuration (mode and status toggles).

## v1.8.2 - AI Integration Functions

This release adds 9 new AI-powered functions using the Gemini API for text generation, classification, extraction, and image analysis.

### New Functions

- **`Zai{apiKey;prompt;model?;maxTokens?;temperature?}`**: Sends a prompt to the AI and returns the response text. Supports Gemini API keys (AIza... or AQ...).
- **`ZaiCtx{apiKey;prompt;model?;maxTokens?;temperature?}`**: Same as `Zai` but automatically injects Discord context (author, server, channel, message) as a system message.
- **`ZaiDecide{apiKey;content;question;model?}`**: Asks the AI a yes/no question about the provided content. Returns strictly `true` or `false`.
- **`ZaiDecideCtx{apiKey;question;model?}`**: Same as `ZaiDecide` but uses the current Discord context instead of provided content.
- **`ZaiExtract{apiKey;content;instruction;model?}`**: Extracts specific information from text based on the instruction (e.g., emails, phone numbers, usernames). Returns `N/A` if not found.
- **`ZaiExtractCtx{apiKey;instruction;model?}`**: Same as `ZaiExtract` but extracts from the current Discord context.
- **`ZaiClassify{apiKey;content;categories;model?}`**: Classifies content into one category from a comma-separated list. Returns the best matching category.
- **`ZaiClassifyCtx{apiKey;categories;model?}`**: Same as `ZaiClassify` but classifies the current Discord context.
- **`ZimageAnalyze{apiKey;imageUrl;prompt;model?}`**: Analyzes an image from a URL using AI vision and returns a text description based on the prompt.

### AI Features

- Default model: `gemini-2.5-flash-lite` (free tier compatible)
- Supports both `AIza...` and `AQ...` API key formats
- Uses `v1beta` API endpoint for maximum model compatibility
- Temperature and token limits configurable per function
- Validated outputs for decision and classification functions

## v1.8.1 - Advanced Moderation Functions

This release adds 8 new moderation detection functions. All use pure logic, math, or regex, no external APIs required.

### New Functions

- **`ZspamDetect{userID;threshold?;windowSeconds?}`**: Tracks message velocity for a user and returns `true` if they've exceeded the threshold within the time window. Defaults: 10 messages / 60 seconds.
- **`ZraidDetect{joinCount;windowSeconds?}`**: Tracks member joins and returns `true` if the guild has exceeded the join threshold within the time window. Defaults: 60 seconds.
- **`ZduplicateDetect{similarityThreshold?}`**: Compares the current message against the last 50 messages in the channel using Levenshtein distance. Returns `true` if a similar message is found. Default threshold: 0.85 (85%).
- **`ZmentionSpamDetect{threshold?}`**: Counts `@user`, `@role`, `@everyone`, and `@here` mentions in the current message. Returns `true` if the count meets or exceeds the threshold. Default: 5.
- **`ZlinkSpamDetect{userID;maxLinks?;windowSeconds?}`**: Tracks messages containing URLs for a user and returns `true` if they've exceeded the limit within the time window. Defaults: 3 links / 60 seconds.
- **`ZcapsDetect{message?;threshold?}`**: Calculates the ratio of uppercase letters to total letters. Returns `true` if the ratio meets or exceeds the threshold. Default: 0.7 (70%).
- **`ZemojiSpamDetect{message?;threshold?}`**: Counts Unicode and custom Discord emojis in a message. Returns `true` if the count meets or exceeds the threshold. Default: 10.
- **`ZnewAccountDetect{userID;minAgeDays?}`**: Extracts the account creation date from the Discord snowflake ID and returns `true` if the account is younger than the minimum age. Default: 7 days.

### Database

- Added `spam_tracker` table, used by `ZspamDetect` and `ZlinkSpamDetect`.
- Added `raid_tracker` table, used by `ZraidDetect`.

## v1.8.0 - Stability, Performance, and API Expansion

This release delivers 11 bug fixes, 3 performance improvements, and 6 new ZBR functions for embeds, JSON, HTTP, and server metadata.

### New Functions

- **Embeds**: `ZeditEmbed{channelID?;messageID;index?}` to edit an existing message's embed by channel and message ID, with optional embed index.
- **JSON**: `ZjsonMerge{target;sourceJson}` for deep-merging a JSON string into the working object at a key path (objects merge recursively; scalars and arrays overwrite).
- **HTTP**: `ZhttpHead{url}` and `ZhttpOptions{url}` for HEAD and OPTIONS request methods.
- **Servers**: `ZserverSplash{guildID?}` and `ZserverDiscoverySplash{guildID?}` returning guild splash and discovery splash CDN URLs.

### Bug Fixes

- Fixed missing `\;` and `\Z` escape sequences in loader brace depth tracking.
- Fixed duplicate reaction function registrations overwriting `max_args`.
- Fixed bitwise operation reading from arg 1 before checking arg 2 requirement.
- Fixed empty `Zdiv` args causing a panic.
- Fixed HTTP response body read failure silently returning an empty string instead of an error.
- Fixed unnecessary `block_in_place` wrapping `block_on` on `JoinHandle`.
- Fixed `total_shards` computed from `ShardManager` runners instead of duplicating shard index.
- Fixed SQL errors not logged to stderr in var getter and reset functions before returning defaults.
- Fixed cooldown race condition by wrapping read-then-set in a SQLite transaction.
- Fixed `file:line` suffix from runtime error propagation.
- Fixed missing graceful shutdown handler for SIGTERM/SIGINT.

### Performance

- Batched `block_in_place` calls in `build_response` to reduce thread pool contention.
- Made `Runtime::run` fully async, eliminating 12 `block_in_place` wrappers.
- Made `execute_code` and `build_response` async for improved concurrency.

### Chore

- Cleaned up import order and formatting in `bot.rs`.
- Replaced `starts_with` URL validation with proper parsing via the `url` crate.

## v1.7.0 - Massive Expansion of Math, String, and Utility APIs

This release introduces over 50 new functions to the ZBR engine, drastically expanding the capabilities for string manipulation, advanced math, randomization, and data validation without requiring external APIs.

### Discord API Extensions

- **ZfetchInvite**: Fetch detailed invite metadata.
- **ZuserLocale**: Retrieve user locale/language settings.
- **ZmessageLink**: Generate Discord message jump-links.

### Math & Number Utilities

- **Zabbreviate**, **ZbaseConvert**, **ZbitWise**, **Zclamp**, **ZdecimalToHex**, **Zdice**, **Zfactorial**, **Zfinancial**, **Zgcd**, **ZhexToDecimal**, **Zhypot**, **ZisEven**, **ZisOdd**, **Zlcm**, **Zlerp**, **ZlistMath**, **Zpercent**, **Zroot**, **Ztruncate**

### String & List Manipulation

- **ZcamelCase**, **Zcensor**, **Zclean**, **Zextract**, **ZfuzzyMatch**, **ZkebabCase**, **ZlistReverse**, **ZlistShuffle**, **ZpascalCase**, **ZrandomCase**, **ZrepeatText**, **ZreverseText**, **ZsnakeCase**, **ZwordCount**

### Visual & Color Utilities

- **ZcolorInvert**, **ZcolorRandom**, **ZhexToHsl**, **ZhexToRgb**, **ZhslToHex**, **ZrgbToHex**

### Technical & Utility

- **ZcharCode**, **Zentropy**, **ZformatBytes**, **ZfromCharCode**, **Zpad**, **ZrelativeTime**, **Zroman**, **ZtimeDiff**, **ZtimeFormat**, **Ztype**, **Zuuid**, **Zvalidate**

## v1.6.0 - System Improvements and Validation

### Core

- **Hot Reload Debouncing**: Added hot reload debouncing (300ms) to prevent multiple reloads on rapid file saves.
- **Recursion Limits**: Added recursion depth limit (max 100) to prevent stack overflows from circular function calls.
- **Debugging**: Added file and line number info to error messages for easier debugging.
- **CLI**: Added `zbr validate` command to check for syntax errors and missing env vars without starting the bot.

## v1.5.6 - Android OS Metadata Support

### Core

- **OS Metadata**: Updated `packages/zbr-linux-arm64/package.json` to explicitly include `android` in the `os` field, ensuring better compatibility and installation support for Android devices via Termux.

## v1.5.5 - Binary Permissions Fix

### Core

- **Binary Permissions**: Fixed an issue in `bin/cli.js` where the resolved runtime binary lacked executable permissions on Unix-based platforms, causing `zbr version` and other commands to fail.

## v1.5.4 - Platform-Specific Package Migration

This release migrates the installation process from a `postinstall` script to platform-specific optional npm packages, improving reliability and compatibility across different operating systems and CPU architectures.

### Core

- **Optional Dependencies**: Replaced `postinstall.js` with 6 platform-specific optional packages (`@zbrlang/zbr-linux-x64`, `@zbrlang/zbr-linux-arm64`, `@zbrlang/zbr-darwin-x64`, `@zbrlang/zbr-darwin-arm64`, `@zbrlang/zbr-windows-x64`, `@zbrlang/zbr-windows-arm64`).
- **Binary Resolution**: Updated `bin/cli.js` to dynamically resolve the binary path from the installed optional package.
- **Android Support**: Added `android` platform normalization to `linux` in `bin/cli.js`.

### CLI

- **`zbr update`**: Reworked to run `npm i -g @zbrlang/zbr@latest` instead of manual binary downloads.

### CI/CD

- **Release Workflow**: Updated `.github/workflows/release.yml` to automatically download, version, and publish the platform-specific packages to npm.

## v1.5.3 - Fixes and Build Target Optimization

This release fixes critical installation issues for Android/Termux and corrects binary path configurations.

### Fixes

- Fixed duplicate key variable in `postinstall.js` causing Android Termux install to fail
- Fixed `cli.js` binary paths pointing to wrong directory and old binary names
- Removed iOS binary build target

## v1.5.2 - Expansion of Function API and Category Reorganization

This release introduces over 30 new functions, organizes webhook and template functionality into dedicated categories, and adds shard-aware utility functions for advanced bot monitoring.

### Core

- **Shard-Awareness**: Added `shard_id` and `total_shards` to `DiscordContext`, allowing bots to query their sharding status.
- **Webhook Consolidation**: Moved all webhook-related functions (`sendWebhook`, `webhookCreate`, `webhookDelete`) into a new, dedicated `webhooks` category.

### New Functions

- **Bot**: `ZcurrentShard`, `ZtotalShards`
- **Member Management**: `ZmemberPending`, `ZmemberSearch`, `ZmemberFlags`
- **Invites**: `ZcreateInviteWithRoles`
- **Templates**: `ZserverTemplates`, `ZcreateServerTemplate`, `ZsyncServerTemplate`, `ZdeleteServerTemplate`, `ZtemplateName`
- **Onboarding**: `ZonboardingEnabled`, `ZonboardingMode`, `ZonboardingDefaultChannels`, `ZonboardingPrompts`
- **Message**: `ZmessageFlags`, `ZforwardMessage`, `ZmessageSnapshot`, `ZsuppressEmbeds`
- **Permissions**: `ZeffectivePerms`, `ZhasPerm`, `ZpermNames`, `ZchannelOverwrites`
- **Voice & Stage**: `ZvoiceRegion`, `ZvoiceQuality`, `ZstageSpeakers`, `ZstageAudience`
- **Webhooks**: `ZeditWebhookMessage`, `ZdeleteWebhookMessage`, `ZgetWebhookMessage`
- **Utility**: `ZsnowflakeTimestamp`, `ZsnowflakeAge`, `ZbulkBan`

### Modifications

- `ZisTimedOut`: Now supports an optional `returnTimestamp` argument.
- `ZinviteInfo`: Now fetches real data for `uses`, `isTemporary`, and `maxAge`.

### CI/CD

- **Multi-Platform Binary Support**: Updated `.github/workflows/release.yml` and `postinstall.js` to build, name, and correctly download platform-specific binaries (Linux x64/arm64, macOS x64/arm64, Windows x64/arm64).
- **HuggingFace Rebuild Fix**: Updated `release.yml` to force a Dockerfile cache bust using `date +%s` during the HF Space rebuild process, ensuring the latest version is always deployed.

## v1.5.1 - Loader Improvements and Escape Fixes

This release improves the command loader's ability to process complex ZBR scripts and adds new escape sequences.

### Core

- **Multi-line Function Support**: Added brace-depth tracking to the command loader, allowing function calls (e.g., `Zdescription{...}`) to span multiple lines.
- **Newline Preservation**: Fixed an issue where consecutive plain-text lines were incorrectly concatenated without newlines.
- **`\Z` and `\}` Escape Support**: Added `\Z` escape sequence to output literal Z-prefixed text and `\}` to escape curly brackets, correctly handling nested braces in multi-line commands.
- **Brace-Aware Commenting**: Updated brace counting logic so that `//` is only treated as a comment marker when at brace depth 0, preventing URL protocol slashes from breaking multi-line command parsing.
- **Registry Injection**: Updated `loader.rs` to correctly pass the function registry during file loading, enabling bracketless function calls in `.zbr` files.

## v1.5.0 - Parser Flexibility and Alias Robustness

This release introduces major improvements to the parser's flexibility, simplifies function invocation, and resolves critical bugs in the alias system and positional argument handling.

### Core

- **Optional Brackets**: Zero-argument function calls no longer require curly brackets (e.g., `Zusername` works the same as `Zusername{}`).
- **Literal Text Handling**: Unknown Z-prefixed identifiers (e.g., `ZUnknown`) without brackets are now treated as literal text instead of causing runtime errors.
- **Nested Bracketless Calls**: Bracketless function calls are now correctly recognized and evaluated even when nested within the arguments of other function calls (e.g., `ZsendMessage{ZchannelID;hello}`).
- **Alias Fixes**: Resolved argument merging issues where aliased function calls were losing arguments, and added validation to ensure the aliased function is a valid ZBR function.

### Argument Parsing

- **Empty Argument Preservation**: `split_args` now correctly preserves empty arguments between semicolons (e.g., `Zfunc{;arg2}` correctly maps `arg2` to index 1).
- **Positional Argument Robustness**: Refactored 161 functions across the codebase to explicitly handle empty string arguments as "use default" values, preventing positional misalignment bugs.

## v1.4.4 - Runtime Aliases and Reply Fix

This release introduces the `Zalias` system for improved code reusability and fixes a bug in message evaluation.

### Core

- **Runtime Aliases**: Added `Zalias{<expression>;<alias_name>}` which allows users to create runtime aliases for any ZBR expression. Aliases are local to the command execution, support chaining, and include a recursion depth guard to prevent infinite loops.
- **Fixed `Zreply` Evaluation**: Resolved a bug where `Zreply{}` inside a concatenated string (e.g. `Hello Zreply{} World`) would short-circuit evaluation, causing subsequent content to be ignored.
- **Ping Precision**: Updated `Zping{}` to return the actual bot gateway latency with 5 decimal places (in milliseconds) for high-precision monitoring.
- **Execution Time Precision**: Updated `ZexecutionTime{}` to return command execution time in milliseconds with 5 decimal places.

## v1.4.3 - Performance and Error Handling Improvements

This release focuses on improving bot performance and robustness by caching execution data and surfacing critical database errors.

### Core

- **AST Caching**: Pre-parses ZBR scripts into an AST on load, eliminating redundant parsing on every execution.
- **Variable Caching**: Implemented a per-execution variable cache in `DiscordContext` to eliminate redundant database reads for the same variable within a single command execution.
- **Regex Optimization**: Moved trigger regex compilation to a `static` initializer, eliminating repeated compilation on every incoming message.

### Error Handling

- **Structured Error Reporting**: Refactored command loading to produce detailed, context-aware error messages (file, line number) when command files fail to parse.
- **Database Error Propagation**: Database write failures are no longer silently ignored and now surface as error messages in Discord.
- **Standardized Error Messages**: Aligned database failure messages with the centralized `error_messages.rs` formatting system (`action_failed_reason`).

## v1.4.2 - Mobile support and version fix

### Distribution

- **Android support**: Added `aarch64-linux-android` binary target; ZBR now runs on Android via Termux.
- **iOS support**: Added `aarch64-apple-ios` binary target; ZBR now runs on iOS via iSH.

### CLI

- **Fixed `zbr version`**: Now reports the actual binary version instead of the stale npm package version.
- **Fixed `zbr update`**: Version is now always accurate after updating.

## v1.4.1 - Parser fix and Zupdate interaction

This release addresses a critical parser bug and introduces a new interaction feature for better message management in Discord.

### Core

- **Fixed Parser Data Loss**: Resolved a bug in `parse_arg` where arguments containing multiple function calls (e.g., inside `Zif`) were being truncated.

### New Functions

- `Zupdate{}`: Signals that an interaction (button/select menu) should update the original message instead of sending a new reply.
- `ZspliceText{text;start;length;replacement}`: Modifies a string by removing a specified number of characters and inserting new text.

## v1.4.0 - Centralized error handling across all functions

All 390+ ZBR functions now share a single centralized error system in `src/error_messages.rs`. Every `FnOutput::error()` call uses the same formatting helpers, producing consistent `Line N: Zfunction - message` output everywhere.

### Core

- **26 centralized error helpers**: `too_few_args`, `expected_snowflake`, `expected_url`, `out_of_range`, `not_found`, `action_failed_reason`, `not_available`, and more, all producing uniform error messages.
- **Every function updated**: All 394+ `FnOutput::error` calls across the codebase now route through `crate::error_messages::*`.
- **Helper modules aligned**: `math/helpers.rs` (`parse_f64`/`parse_i64`), `permissions/helpers.rs`, `audit/helpers.rs`, and `json/helpers.rs` all use the centralized system.
- `src/error_messages.rs` added: single source of truth for error messaging.

## v1.3.0 - In-process engine, automod, polls, soundboard, and utility functions

This release eliminates the HTTP runtime server, running the engine in-process for lower latency and simpler deployment. It also adds 5 new function categories and over 30 new functions.

### Core

- **Removed HTTP runtime server**: The Axum-based HTTP server (`/run` endpoint) is gone. Code execution now happens directly in-process via the new `executor` module, eliminating network overhead and the need for `axum`, `tower`, and `tower-http` dependencies.
- **SSRF Protection**: HTTP functions now validate URLs against a blocklist of private/reserved IPs and known dangerous hostnames before executing requests.
- **Header Validation**: `ZhttpAddHeader` blocks dangerous headers (cookie, host, connection, transfer-encoding, etc.) for security.
- **Auto Content-Type**: HTTP requests with JSON-like bodies now auto-detect and set `Content-Type: application/json` when no content type header is present.
- `ZstartThread` now accepts a 6th `private` argument to create private or public threads.
- Commented-out `ZonlyForIDs` guard added to the eval example command.
- Added `url`, `base64`, `sha2`, `md-5` dependencies.

### New function categories

**Automod**
`ZautomodRule`, `ZautomodRuleCreate`, `ZautomodRuleEdit`, `ZautomodRuleDelete`, `ZautomodRules`
Alias: `ZautomodRuleUpdate` → `ZautomodRuleEdit`

**Application Emojis**
`ZappEmojis`, `ZappEmojiCreate`, `ZappEmojiDelete`

**Polls**
`ZpollAddAnswer`, `ZpollAllowMultiselect`, `ZpollAnswerVoters`, `ZpollAnswerVotes`, `ZpollCreate`, `ZpollEnd`, `ZpollGet`, `ZpollSend`

**Soundboard**
`ZsoundboardCreate`, `ZsoundboardDefaultSounds`, `ZsoundboardDelete`, `ZsoundboardEdit`, `ZsoundboardPlay`, `ZsoundboardSound`, `ZsoundboardSounds`

**Utility**
`Zbase64Decode`, `Zbase64Encode`, `Zduration`, `Zentitlements`, `Zmd5`, `Zsha256`, `Zskus`

### New individual functions

**Channel**: `ZsyncPerms`
**Forum**: `ZforumPostLock`, `ZforumPostPin`
**Message**: `ZpinList`
**Server**: `ZserverLockdown`, `ZserverModify`, `ZeditWelcomeScreen`, `ZwelcomeScreen`
**Sticker**: `ZstickerCreate`, `ZstickerEdit`
**Thread**: `ZthreadArchive`, `ZthreadList`, `ZthreadMetadata`, `ZthreadPin`, `ZthreadUnarchive`
**Voice**: `ZvoiceRequestToSpeak`, `ZvoiceStatus`, `ZvoiceSuppress`

## v1.2.0 - Bot owner fix, server/thread/voice functions, and CLI improvements

This release fixes bot owner resolution for team/group bots, adds new server/thread/voice functions, improves CLI command support, and expands project initialization.

### Core

- Fixed `botOwnerID` so it returns the actual bot owner instead of the team ID when the bot is part of a team/group.
- Added `version`, `list`, and `new <type>` CLI commands.
- Updated `init` to support creating a project in a new folder via `init <folder>`.
- Removed archived bot voice helper code from `archive/bot-voice`.

### Functions added

**Server functions**

- `serverChannels`, `serverRoles`

**Thread functions**

- `threadArchived`, `threadLocked`, `threadParentID`

**Voice functions**

- `voiceEmpty`, `voiceFull`, `voiceNew`, `voiceOld`

## v1.1.0 - Audit & Event Additions

This release adds a new audit-log function category and several gateway-based event triggers.

### Audit

- Added a new `audit` function category exposing functions:
  - `ZauditCount`, `ZauditEntries`, `ZauditLatest`, `ZauditEntryID`, `ZauditEntryUser`, `ZauditEntryAction`, `ZauditEntryTarget`, `ZauditEntryReason`, `ZauditEntryChanges`
- Functions fetch and return guild audit log data via the Discord API (JSON output for structured fields).

### Events

- Added new triggers: `onBotJoin`, `onBotLeave`, `onBoostAdd`, `onBoostRemove`.
- `onBotJoin` and `onBotLeave` map to runtime guild join/leave events and fire only for guilds the bot joins or leaves while online.
- Boost event detection implemented via guild update comparisons of `premium_subscription_count`.

## v1.0.0 - Production Release

End of Alpha and the first stable production release. This version introduces the official ZBR CLI, automated installation, and multi-OS support.

### CLI & Distribution

- **New ZBR CLI**: The entire engine is now managed via a unified global command: `zbr`.
- **Project Initialization**: `zbr init` instantly bootstraps a new project with a recommended folder structure, configuration files, and example scripts.
- **Unified Runner**: `zbr run` launches the high-performance Rust execution engine and starts your bot.
- **Multi-OS Support**: Official support and pre-built binaries for **Linux (x64)**, **macOS (x64 & ARM64)**, and **Windows (x64)**.
- **Smart Installation**: Distributed via npm with a tiny footprint; the CLI automatically downloads the correct binary for your system on install.

### Features

- Includes all features and functions from **Alpha v5** and earlier. Scroll down to see the full history from Alpha v1 to v5.

## Alpha v5

Loop system, async execution, full voice channel coverage, scheduled events, forum channels, stage channels, stickers, invite management, regex, extended string and math utilities, and more.

### Core

- **Loop system**: `Zrepeat{N;code}` runs a code block N times (max 1000); `ZforSplit{code}` iterates over the current split text; `ZforJson{key;...;code}` iterates over a JSON array at a key path. All three are lazy-evaluated. `ZloopIndex{}` and `ZloopValue{}` expose the current iteration state inside any loop body
- **Async execution**: `Zasync{name;code}` spawns a named background task that runs the code block concurrently; `Zawait{name}` blocks until that task completes and returns its result
- **Deferred execution**: `Zdelay{duration;code}` runs a code block after a delay (e.g. `10s`, `2m`) in a background task; `ZreplyIn{duration;content}` replies to the trigger message after a delay. Both are fire-and-forget and cancelled on restart

### Functions added

**Moderation functions**
`Zmute`, `Zunmute`, `Zdeafen`, `Zundeafen`

**Voice functions**
`ZisInVoice`, `ZuserVoiceChannel`, `ZuserStreaming`, `ZuserSelfDeafened`, `ZuserSelfMuted`, `ZuserServerDeafened`, `ZuserServerMuted`, `ZvoiceKick`, `ZvoiceMove`, `ZvoiceMembers`, `ZvoiceMemberCount`, `ZvoiceBitrate`

**Math functions**
`Zabs`, `Zpow`, `Zround`

**String functions**
`ZstartsWith`, `ZendsWith`, `ZindexOf`, `Zsubstring`, `ZpadLeft`, `ZpadRight`, `ZregexMatch`, `ZregexReplace`

**Time functions**
`ZfromTimestamp`, `ZtimeDiff`

**Channel functions**
`ZchannelCreated`, `ZchannelWebhooks`, `ZchannelInvites`

**Invite functions**
`ZcreateInvite`, `ZdeleteInvite`

**Role functions**
`ZroleMemberCount`, `ZroleMembers`

**User functions**
`ZisModerator`

**Message functions**
`ZmessageLink`

**HTTP functions**
`ZhttpGetHeader`, `ZhttpRemoveHeader`

**Stage functions**
`ZstageCreate`, `ZstageEdit`, `ZstageDelete`, `ZstageTopic`

**Sticker functions**
`ZserverStickers`, `ZstickerCount`, `ZstickerName`, `ZstickerID`, `ZstickerExists`, `ZstickerDescription`, `ZstickerEmoji`, `ZdeleteSticker`

**Event functions**
`ZserverEvents`, `ZeventCount`, `ZcreateEvent`, `ZeditEvent`, `ZdeleteEvent`, `ZeventName`, `ZeventDescription`, `ZeventStart`, `ZeventEnd`, `ZeventStatus`, `ZeventChannel`, `ZeventSubscribers`

**Forum functions**
`ZforumTags`, `ZforumTagID`, `ZforumTagEmoji`, `ZforumTagModerated`, `ZcreateForumTag`, `ZeditForumTag`, `ZdeleteForumTag`, `ZforumPosts`, `ZforumPostCount`, `ZcreatePost`, `ZpostTags`, `ZsetPostTags`

## Alpha v4

Moderation, message operations, HTTP requests, JSON manipulation, full control flow, error handling, and the component/interaction system.

### Core

- `#type interaction`: new command type for component interaction handlers
- `#type event`: new command type for Discord gateway event handlers
- `onInteraction{id?}` trigger: runs when a button, select menu, or modal is submitted. Specific handler (`onInteraction{my_button}`) takes priority over catch-all (`onInteraction`)
- `ZcustomID{}`: returns the custom_id of the current interaction
- `ZinputValue{fieldID}`: reads a submitted modal text input field
- `Zdefer{}`: defers an interaction response
- `ZsuppressErrors{text?;embedIndex?}`: suppress errors and show a custom message or embed instead
- `ZtryRun{code;fallback?}`: lazy try/catch
- `Zstop{}`: halt execution silently
- `Zerror{message}`: halt with a custom error message
- `ZonlyIf{condition;error}`: guard function
- `ZargsCheck{min;max?;error}`: validate argument count
- `Znot{value}`: flip a boolean
- `ZisBoolean`, `ZisInteger`, `ZisNumber`, `ZisSlash`, `ZisValidHex`: type check functions
- `ZhttpAddHeader{}`: add headers for subsequent HTTP requests
- `ZhttpStatus{}`, `ZhttpResult{key;...}`: read HTTP response status and JSON body
- Full JSON object system with mutable state per execution
- `Zurl{mode;text}`: URL encode/decode
- `ZbyteCount`, `ZargCount`, `ZcheckContains`, `ZremoveLinks`: new string utilities
- `ZgetTimestamp{unit?}`: Unix timestamp
- `ZuserJoined{userID?;format?}`: guild join date
- `ZvarExistError{name;error}`: halt if global variable doesn't exist
- `ZonlyIfMessageContains{message;word;...;error}`: guard by message content

### Functions added

**Moderation functions**
`Zban`, `Zkick`, `Zunban`, `Ztimeout`, `ZuntimeOut`, `Zclear`, `ZgetBanReason`, `ZisBanned`, `ZisTimedOut`

**Message functions**
`Zdm`, `ZdeleteMessage`, `ZeditMessage`, `Zephemeral`, `ZisMentioned`, `Zmentioned`, `ZmessageID`, `ZrepliedMessageID`, `ZpinMessage`, `ZunpinMessage`, `ZpublishMessage`, `ZgetAttachments`, `ZgetMessage`, `ZgetEmbedData`, `ZisMessageEdited`, `ZuseChannel`

**HTTP functions**
`ZhttpGet`, `ZhttpPost`, `ZhttpPut`, `ZhttpDelete`, `ZhttpPatch`, `ZhttpAddHeader`, `ZhttpStatus`, `ZhttpResult`

**JSON functions**
`ZjsonParse`, `ZjsonGet`, `ZjsonSet`, `ZjsonUnset`, `ZjsonExists`, `ZjsonClear`, `ZjsonStringify`, `ZjsonPretty`, `ZjsonArray`, `ZjsonArrayAppend`, `ZjsonArrayUnshift`, `ZjsonArrayPop`, `ZjsonArrayShift`, `ZjsonArrayReverse`, `ZjsonArraySort`, `ZjsonArrayCount`, `ZjsonArrayIndex`, `ZjsonJoinArray`

**Control functions**
`Zif`, `Znot`, `ZcheckCondition`, `ZonlyIf`, `ZargsCheck`, `ZisBoolean`, `ZisInteger`, `ZisNumber`, `ZisSlash`, `ZisValidHex`

**Error functions**
`Zstop`, `Zerror`, `ZsuppressErrors`, `ZtryRun`

**Component functions**
`ZaddButton`, `ZnewSelectMenu`, `ZaddSelectMenuOption`, `ZaddUserSelect`, `ZaddRoleSelect`, `ZaddMentionableSelect`, `ZnewModal`, `ZaddTextInput`, `ZeditButton`, `ZeditSelectMenu`, `ZeditSelectMenuOption`, `ZremoveAllComponents`, `ZremoveButtons`, `ZremoveComponent`, `Zdefer`, `ZinputValue`, `ZcustomID`, `ZgetUserSelectUserID`, `ZgetUserSelectUserIDs`, `ZgetUserSelectUserCount`, `ZgetRoleSelectRoleID`, `ZgetRoleSelectRoleIDs`, `ZgetRoleSelectRoleCount`, `ZgetMentionableSelectUserID`, `ZgetMentionableSelectUserIDs`, `ZgetMentionableSelectUserCount`

## Alpha v3

User, role, channel, server, and bot functions. Full Discord entity coverage.

### Core

- Context functions: `Zmessage`, `Zoption`, `ZuserID`, `ZchannelID`, `ZguildID`, `ZroleID`, `Zusername`
- `Zenabled{}`: enable/disable a command at runtime
- `ZallowUserMentions{}`, `ZallowRoleMentions{}`: control which mentions the bot pings
- `Zephemeral{}`: make slash command responses ephemeral
- `ZuseChannel{}`: redirect bot output to a different channel

### Functions added

**User functions**
`ZuserAvatar`, `ZuserServerAvatar`, `ZuserBadge`, `ZuserBanner`, `ZuserBannerColor`, `ZuserExists`, `ZuserPerms`, `ZchangeNickname`, `ZdisplayName`, `ZuserStatus`, `ZisAdmin`, `ZisBooster`, `ZisBot`, `ZisUserDMEnabled`, `ZuserJoined`, `ZcreationDate`

**Role functions**
`ZroleColor`, `ZroleCount`, `ZroleExists`, `ZroleGrant`, `ZroleID`, `ZroleName`, `ZroleNames`, `ZrolePerms`, `ZrolePosition`, `ZhasRole`, `ZhighestRole`, `ZlowestRole`, `ZhighestRoleWithPerms`, `ZlowestRoleWithPerms`, `ZuserRoles`, `ZcreateRole`, `ZdeleteRole`, `ZmodifyRole`, `ZmodifyRolePerms`, `ZcolorRole`, `ZsetUserRoles`, `ZisHoisted`, `ZisMentionable`

**Channel functions**
`ZchannelCount`, `ZchannelExists`, `ZchannelName`, `ZchannelNames`, `ZchannelPosition`, `ZchannelTopic`, `ZchannelType`, `ZcategoryChannels`, `ZcategoryCount`, `ZcategoryID`, `ZafkChannelID`, `ZrulesChannelID`, `ZsystemChannelID`, `ZdmChannelID`, `ZparentID`, `ZisNSFW`, `ZlastMessageID`, `ZlastPinTimestamp`, `ZgetSlowmode`, `ZslowMode`, `ZvoiceUserLimit`, `ZcreateChannel`, `ZdeleteChannels`, `ZdeleteChannelsByName`, `ZmodifyChannel`, `ZeditChannelPerms`

**Server functions**
`ZserverName`, `ZserverOwner`, `ZserverIcon`, `ZguildBanner`, `ZserverDescription`, `ZserverVerificationLevel`, `ZmembersCount`, `ZboostCount`, `ZboostLevel`, `ZafkTimeout`, `ZguildExists`, `ZserverEmojis`, `ZserverInvite`, `ZinviteInfo`

**Bot functions**
`ZbotID`, `ZbotOwnerID`, `ZbotTyping`, `Zping`, `Zuptime`, `ZexecutionTime`, `ZserverCount`, `ZallMembersCount`, `ZserverNames`, `ZcommandName`, `ZcommandTrigger`, `ZcommandsCount`, `ZbotCommands`, `ZslashCommandsCount`, `ZslashID`, `Zenabled`

## Alpha v2

Reactions, emojis, text splitting, permissions, threads, and blacklists. Introduced the `Zif` condition system.

### Core

- `Zif{condition;then;else?}`: lazy conditional evaluation with `==`, `!=`, `>`, `<`, `>=`, `<=`, `contains`, `startsWith`, `endsWith`, `&&`, `||` operators
- `ZcheckCondition{}`: evaluate a condition string and return `true`/`false`

### Functions added

**Reaction functions**
`ZaddReactions`, `ZaddCmdReactions`, `ZaddMessageReactions`, `ZgetReactions`, `ZclearReactions`, `ZuserReacted`

**Emoji functions**
`ZaddEmoji`, `ZcustomEmoji`, `ZemojiExists`, `ZemojiName`, `ZemoteCount`, `ZisEmojiAnimated`, `ZremoveEmoji`

**Text split functions**
`ZtextSplit`, `ZsplitText`, `ZgetTextSplitIndex`, `ZgetTextSplitLength`, `ZjoinSplitText`, `ZremoveSplitTextElement`, `ZeditSplitText`

**Permission functions**
`ZcheckUserPerms`, `ZignoreChannels`, `ZonlyAdmin`, `ZonlyBotChannelPerms`, `ZonlyBotPerms`, `ZonlyForCategories`, `ZonlyForChannels`, `ZonlyForIDs`, `ZonlyForRoles`, `ZonlyForRoleIDs`, `ZonlyForServers`, `ZonlyForUsers`, `ZonlyNSFW`, `ZonlyPerms`

**Thread functions**
`ZstartThread`, `ZeditThread`, `ZthreadAddMember`, `ZthreadRemoveMember`, `ZthreadMessageCount`, `ZthreadUserCount`

**Blacklist functions**
`ZblackListIDs`, `ZblackListUsers`, `ZblackListRoles`, `ZblackListRolesIDs`, `ZblackListServers`

## Alpha v1

Initial release. Established the core runtime, parser, and execution model.

### Core

- ZBR scripting language runtime built in Rust
- Line-by-line execution with `Z`-prefixed function call syntax
- Argument parsing with `;` separator, nested function calls, escape sequences (`\{`, `\;`, `\\`)
- `#trigger`, `#name`, `#type`, `#description`, `#scope`, `#option` command header system
- Prefix command support (`#type prefix`)
- Slash command support (`#type slash`) with typed options
- Hot-reload: `commands/` folder is watched and reloaded on file change
- HTTP runtime server (Axum): bot sends context, runtime evaluates and returns response
- SQLite persistence via sqlx for variables and cooldowns
- `Zeval{}`: evaluates ZBR code dynamically at runtime
- `Zreply{}`: makes the bot reply to the triggering message

### Functions added

**Embed functions**
`Ztitle`, `ZtitleURL`, `Zdescription`, `Zcolor`, `Zauthor`, `ZauthorIcon`, `ZauthorURL`, `Zfooter`, `ZfooterIcon`, `Zthumbnail`, `Zimage`, `Ztimestamp`, `ZaddField`, `ZsendEmbed`, `ZsendMessage`, `ZwebhookCreate`, `ZwebhookDelete`, `ZsendWebhook`

**Math functions**
`Zsum`, `Zsub`, `Zdiv`, `Zmulti`, `Zcalculate`, `Zceil`, `Zfloor`, `Zmax`, `Zmin`, `Zmodulo`, `Zsqrt`, `Zsort`, `Zrandom`

**Time functions**
`Ztime`, `Zdate`, `Zday`, `Zmonth`, `Zyear`, `Zhour`, `Zminute`, `Zsecond`

**Variable functions**
`ZgetUserVar`, `ZsetUserVar`, `ZresetUserVar`, `ZgetServerVar`, `ZsetServerVar`, `ZresetServerVar`, `ZgetChannelVar`, `ZsetChannelVar`, `ZresetChannelVar`, `ZgetVar`, `ZsetVar`, `Zvar`, `ZlistVar`, `ZvarExists`

**String functions**
`Zlowercase`, `Zuppercase`, `ZcharCount`, `ZlinesCount`, `ZnumberSeparator`, `ZcropText`, `ZreplaceText`, `Ztitlecase`, `ZtrimContent`, `ZtrimSpace`

**Random functions**
`ZrandomCategoryID`, `ZrandomChannelID`, `ZrandomGuildID`, `ZrandomMention`, `ZrandomRoleID`, `ZrandomString`, `ZrandomText`, `ZrandomUser`, `ZrandomUserID`

**Cooldown functions**
`Zcooldown`, `ZserverCooldown`, `ZglobalCooldown`, `ZgetCooldown`, `ZchangeCooldownTime`
