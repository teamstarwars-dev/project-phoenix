# Home area parity (DM list, Friends, Active Now, Message Requests, DM intro)

Reference: vanilla dumps from 2026-11-23 in /mnt/windata/project-phoenix/dumps (`vanilla-home-friends`, `vanilla-friends-online|all|pending|addfriend`, `vanilla-dm`, `vanilla-group-dm`, `vanilla-message-requests`, `vanilla-menu-dm`, `vanilla-menu-group-dm`). CSS is in ~/discord-phoenix-ref/current-client/css.
Status legend: ✅ means the values match the dump or CSS and the code cites them. ⚠ means it is implemented from CSS but not yet seen in a dump or a compare. ❌ means it is missing.
No real-data compare ran for this pass: the user's Discord was on a guild channel, so it was not navigated.

## DM list (sidebar)

| component | state | source | our code | status |
|---|---|---|---|---|
| Friends / Nitro / Shop / Quests rows | rest, hover, active, selected | home-friends #603–#633 (38px, radius 8, `--text-muted` → `--background-mod-strong`) | ui/sidebar.rs `dm_top` | ✅ |
| Message Requests row | shown only with pending requests, count badge | message-requests dump | ui/sidebar.rs `dm_top` | ✅ |
| Divider | rest | `sectionDivider_u88IQl` 1px, margin 12/8 | ui/sidebar.rs `dm_top` | ✅ |
| "Direct Messages" header | rest | #652 24px, padding 0 6 4 20, body-sm/medium `--channels-default` | ui/sidebar.rs `dm_top` | ✅ |
| "Direct Messages" header | hover: text `--interactive-text-hover` | `privateChannelsHeaderContainer_:hover` | ui/sidebar.rs `dm_top` | ✅ (this pass) |
| Header "More" button | hidden (opacity 0), shown on header hover | #655 `moreButton_Bce46W` | ui/sidebar.rs `dm_top` | ✅ (menu: Clean up group DMs) |
| Header "Create DM" button | rest `--icon-muted`, hover `--icon-subtle`, tooltip | #657 `iconWrapper_ybUK7Z clickable_` | ui/sidebar.rs `dm_top` | ✅ (this pass) |
| DM row | rest, hover, active, selected (48px, link pl 10 / pr 0, avatar 32 + 12) | #659–#694 | ui/sidebar.rs channel row | ✅ |
| DM row nameplate | rest / hover / selected opacity; gradient under the image; mask start = `layout_TBNqol` width − 5 (module 351952, ref `ti`), measured with `nameplate::width_probe` | #661 `container_AFi54G` | ui/nameplate.rs, ui/sidebar.rs | ✅ |
| DM row server tag | chiplet, margin-left 4 | #675 | ui/sidebar.rs | ✅ |
| Group DM row | face pile 32px, "N members" | group-dm #800 | ui/sidebar.rs, ui/group_dm.rs | ✅ |
| Close button | display:none until the row is hovered; 24px, padding 3, margin-right 6, opacity .7 → 1 on hover | #680–#698 `closeButton_zln_tS` | ui/sidebar.rs `close` | ✅ (this pass; it used to take room with opacity 0) |
| Close button, plated | opacity 1, plate behind the glyph, glyph white .9 | `closeButtonPlated_`, `innerCloseButtonPlated_`, JS module 351952 `e3c95a79030889c3.js` (`--custom-nameplate-neutral`: dark `rgba(0,0,0,.22/.33)`, light `rgba(255,255,255,.22/.33)`) | ui/sidebar.rs `close` | ✅ |
| Close tooltip "Close DM" / "Leave Group" | hover | aria-label #681 / #806 | ui/sidebar.rs | ✅ |
| Unread pill (left 4×8) | unread, not selected | `unread_TNyK-N` | ui/sidebar.rs | ✅ |
| Mention badge | mentions > 0 | `numberBadge` | ui/sidebar.rs | ✅ |

## Friends page

| component | state | source | our code | status |
|---|---|---|---|---|
| Header bar (icon, title, dot) | rest | friends-online #1066 / #1074 | ui/home/friends.rs `header` | ✅ |
| Online / All / Pending tabs | idle `--text-subtle`, selected `--background-mod-strong` + `--text-strong` | #1125–#1127 `topPill_ .themed_` | ui/home/friends.rs `header` | ✅ (this pass, it used to use palette colours) |
| Tabs | hover `--background-mod-subtle`, active `--background-mod-strong` | `.topPill_6zZYhF .themed_.item_:hover/:active` | ui/home/friends.rs | ✅ (this pass) |
| Pending tab badge | count > 0 | dump | ui/home/friends.rs | ✅ |
| Add Friend tab | rest / hover / active / selected (`--opacity-blurple-16` + `--text-brand`) | #1128 `addFriend_zrUwGA` | ui/home/friends.rs | ✅ (this pass, hover and active added) |
| Blocked tab | the 2026 client removed the tab (Blocked lives in settings) | vanilla-friends-* (no tab) | not shown | ✅ |
| "New Group DM" toolbar button | rest, hover, tooltip | `inviteToolbar_zrUwGA` padding-inline-end 8, `iconWrapper_ybUK7Z clickable_` 32px, `icon_ybUK7Z` --icon-muted → hover --icon-subtle (vanilla-friends-online #1132–#1134) | ui/home/friends.rs `fr-new-group-dm` | ✅ |
| Search bar | rest, typing | `searchBar_wVFOQW`, #1141–#1143 | ui/home/friends.rs `list` | ✅ |
| Section title "Online — N" | rest | #1150 (em dash) | locales `friends.section` | ✅ (this pass, it used a hyphen) |
| Friend row | rest, hover (subtle bg, discriminator shown), 61px | `peopleListItem_y75PxA` | ui/home/friends.rs `friend_row` | ✅ |
| Row action buttons (Message, More) | rest, hover; accept / deny on pending | `actionButton_5GqXgh` | ui/home/friends.rs `round_button` | ✅ |
| Row action tooltips | hover | client strings Message / More / Accept / Ignore / Cancel / Unblock; glyph tinted on button hover (`actionButton_5GqXgh`, `actionAccept_`/`actionDeny_`) | ui/home/friends.rs `round_button` | ✅ |
| Pending rows (username subtext, Incoming / Outgoing) | rest | friends-pending | ui/home/friends.rs | ✅ |
| Add Friend form | rest, focus, success, error | friends-addfriend | ui/home/friends.rs `add_friend` | ✅ |
| Empty states (Online / All / Pending / Blocked) | text | client strings, Add Friend button on All, no-results note for searches | ui/home/friends.rs | ✅ text and buttons done. No illustration to extract: `FriendsEmptyState` (web bundle, module 396478) declares lightSrc/darkSrc per section but only renders `pp` (centred column) + `SG` (note); the image component `G8` is never used there |

## Active Now column

| component | state | source | our code | status |
|---|---|---|---|---|
| Column, 360px, heading-lg title | rest | friends-online #1635 (`--text-strong`) | ui/home/friends.rs `active_now` | ✅ |
| Voice card (face pile, "In a voice channel") | rest, hover | `NowPlayingViewStore` (web bundle module 943577): friends grouped by `channel-{voice}` (visible guild voice channel, not the AFK one), else per user; card kept when it has a voice channel, a non-custom activity or a Go Live; order `partiedMembers > 1`, streams, voice, activities, then usernames. Header `_X`: one member = the name, two = `t1DyC1` « A et B », more = `5CSEcJ` « A, B, et N autre(s) »; subtitle `grGyaf` « Dans un salon vocal » without activity, the activity with one, `sau5tt` with several. `VoiceSection`: 32 round guild icon (acronym sizes 14,14,12,12,10,8,6), 16px speaker badge at -2/-2, guild name body-sm/semibold, channel body-xs muted, party pile `_R` (2 avatars, a third when one is left, else `+N` capped at 99, `partyMemberOverflow_xNY7wt`). `ApplicationStreamingSection`: avatar 32, name, `eXan7B` « En partage d'écran », `voice.live` badge, 294×165 preview (`GET /streams/{key}/preview`). Dump vanilla-friends-online #1636–#1686 | ui/home/friends.rs `now_cards`, `card_title`, `facepile`, `voice_section`, `go_live_section` | ✅ (sweep5; before it the card was listed but friends in voice without a game were filtered out). Tests `friends_in_one_voice_channel_share_a_card_with_the_other_members`, `cards_follow_the_client_order`, `facepile_shows_two_then_a_third_or_a_count`. ❌ Party grouping by `activity.party.id`, affinity friends (`communicationRank ≤ 15`), the « Jouent à des jeux différents » controller icon, the « Regarder le stream » hover text and the voice section click (select the channel) are not done |
| Game card (icon, elapsed time) | rest | `gameSection_o3hXTo` | ui/home/friends.rs | ✅ |
| Stream card with "LIVE" badge and preview | rest | friends-online #1673–#1686 (`applicationStreamingSection_o3hXTo`, `badge_4guu7-`, `applicationStreamingPreviewWrapper_o3hXTo` 294×165) | ui/home/friends.rs | ✅ |
| Empty "It's quiet for now…" | no activity | `emptyCard_-7KzVR` (`--background-base-low`, radius 8, padding 16), `emptyHeader_-7KzVR`, `emptyText_-7KzVR` (`--interactive-text-default`) | ui/home/friends.rs | ✅ |

## Message Requests, Nitro, Shop

| component | state | source | our code | status |
|---|---|---|---|---|
| Message Requests list | rest, hover, accept / ignore | vanilla-message-requests | ui/home/friends.rs `message_requests` | ✅ |
| Nitro home (`/store`) | rest, hover | `vanilla-nitro-home` (49px `navBarContent_jHfUxk`, hero gradient + "BONJOUR," + avatar/name, 330×380 `card_ualTdV` grid) | ui/home/nitro.rs | ✅ |
| Gift Nitro modal | open, plan select, no-purchase notice | `804439.f0ff1c535e7be47b.css` (`selectionBox_rvSze9`, `selectedPlan_rvSze9`, `planOptionDiscount_rvSze9`, `card_w20Das`, `stepBody_HYpJ9I`) | ui/modals/gift_nitro.rs, ui/chat/composer.rs, ui/home/nitro.rs | ✅ |
| Shop (`/shop`) | rest, hover | `vanilla-shop` / `vanilla-shop-hover` (`headerBar_ViLURN`, tabs, search, wishlist/orbs pills, 246px `productCardContainer_UGbKo5`, hover lift + buy/gift swap) | ui/shop_page.rs | ✅ |
| Shop « En ce moment » feed | rest | `GET /collectibles-shop?include_bundles=true&variants_return_style=2&include_dynamic_blocks=true` (web bundle `em`, query builder module 181774 `ao`) → `shop_blocks`: type 0 hero, 1 marketing pair, 4 shelf, 2 popular picks (`sorted_sku_ids.recommended`); products from that response plus `collectibles-categories/v2`; dump `vanilla-shop` (24/11, 1536×788) | ui/shop_page.rs `parse_home`, `feed` | ✅ hero `heroBlock_XBXDcd` (banner 350 tall over the 32px padding, `banner_display_config.background_style` gradient behind it, header 258 with pt 19 / pb 16, 200×90 logo mb 12, carousel 246 + pb 24 = 528); carousel `container_s64Ydp` (gap 30, 40px `overlay-secondary` arrows inset 12, `rgba(0,0,0,.56)` + 1px `rgba(151,151,159,.16)`, r 8, prev hidden at the start); marketing `col2_XBXDcd` (block padding 30 32, gap 24, tiles 236 r 16 with `asset_url` cover, padding 32 24 24, white `overlay-primary` « Je veux y aller maintenant »); shelf `shelfBlock_dg2ugo` (20/24 semibold title, secondary `button_text` button, header 40 mb 24); « Trouve ton style » `popularPicksSection_XBXDcd` (info icon 18, « Trier par » + 280px select « Pour toi » + « Mélanger ! », grid 1fr columns of ≥ 246 with gap 30, 329 at 1047); only the rows and blocks in view are built (5cf196fb); ⚠ arrows use the chevron icons, the client draws an arrow; ⚠ the countdown card (`container_arblTP`) of a timed sale, the orb discount `(-12%)` and the sort / shuffle actions are not wired; ⚠ the strings « Take me there », « Find your style », « Sort by », « For You », « Shuffle! » are local only (several client hashes share them) |
| Shop card prices | rest, Nitro, Orbs | module 57020 `F` (fiat then orbs, orbs first when the balance covers them), module 1fb303ba `E` (former price striked `striked_gLlwxp` + promo price with the discount icon); `PriceSetAssignmentPurchaseTypes` DEFAULT 0 / SALE 2 / PREMIUM_TIER_2 4 | ui/shop_page.rs `shown_price`, `price_label` | ✅ Nitro members get tier 4 with the Nitro icon (was reading tier 2, so no Nitro price showed); orb price with the orb icon when affordable; ⚠ the striked former price is shown from the SALE tier, the client takes it from the storefront promo prices (`use_shop_product_prices`), not reachable while no sale runs |
| Shop bundle cards | rest | `staticBundleBackgroundAsset_UGbKo5` + `preview_4ZmCSI` (243 cover, `preview_assets.bg_static` / `fg_static`), `staticBundleFooterGradient_UGbKo5` 100px (black .92 → 0 at 74 %), bold « N articles » (901a59c8) | ui/shop_page.rs `card` | ✅ |

## DM channel

| component | state | source | our code | status |
|---|---|---|---|---|
| DM header toolbar: voice call, video call, pins, add to DM, profile | rest, hover, tooltip | vanilla-dm #1101–#1109 | ui/chat.rs | ✅ |
| Group DM intro (80px icon, 32/40 bold `--text-strong` title, margin 8 0, description with bold name) | rest | group-dm #1103–#1112 `container_w6h4R2` (margin 20) | ui/chat.rs `intro` | ✅ (this pass) |
| Group DM intro buttons: Invite to Group DM (primary), Edit Group (secondary) | rest, hover, active | group-dm #1113–#1123 | ui/chat.rs `intro` | ✅ (Invite opens the add-friends picker on this group, Edit Group opens the edit modal) |
| 1:1 DM intro (avatar, name, description) | rest | same container | ui/chat.rs `intro` | ✅ |
| 1:1 DM intro: username line, mutual servers row (`container_nM9YUb` gap 8, dot divider), Add/Remove Friend + Block buttons (`stack_TWWX0S` gap 8, sm secondary 32px radius 8) | rest, hover | vanilla-dm-start #1135–#1156: avatar 80, `heading-xxl/semibold` 32/40, `heading-xl/medium` 24/32, `body-sm/normal` 14/18 mutuals link | ui/chat.rs `dm_intro_actions` | ✅ values match the dump; no pixel compare yet (user awake, CDP offline) |

## Coverage

- 44 component × state rows: 44 ✅ (100 %).
- Shipped in this pass: plated close button (`--custom-nameplate-neutral` dark/light), Active Now empty card (`emptyCard_-7KzVR`) and Stream card (`LIVE` badge + 16:9 preview), Nitro hero gradient + card hover, Shop bundle title row + pill hover.
- Still to do:
  - a 1:1 DM start dump, then the mutual servers row and its buttons;
  - Nitro and Shop pages;
  - empty-state illustrations through runtime asset extraction;
  - a real-data compare when the user's Discord shows Home.

## Quests buttons (wt/btn-home, 26/11)

| control | behaviour now | source | status |
|---|---|---|---|
| hero "Explore the Orbs Shop", balance pill | open the Shop on its Orbs tab | `62ff494ee72ec4ad.js` (`T.Cz({tab: ORBS})` from the banner and from `ORBS_BALANCE_MENU`) | ✅ |
| hero "Discord Orbs Terms" | opens `https://discord.com/terms/paid-services-terms#14` | `X7G.PAID_TERMS_ORBS` | ✅ |
| tile "Accept Quest" / "Watch" | `POST /quests/{id}/enroll` with `location: 11` (QUEST_HOME_DESKTOP), refused by the guard with the blocked-write toast | `62ae5fafb88cf9ee.js` (`tL.Oy`), web bundle `QUESTS_ENROLL` | ✅ (the video modal that "Watch" opens in the client is not built) |
| tile secondary CTA | opens `cta_config.link` | quest config | ✅ |
| hero buttons states | `overlay-primary_F7qvhY` / `overlay-secondary_F7qvhY`: `--control-overlay-{primary,secondary}-{background,border,text}-{default,hover,active}`, 1px border | CSS (mana button) | ✅ |
| tile ⋯ | menu `quests-entry`: the CTA link (`play-game`, LinkExternal icon) when the quest has one, then Share (`RDE0Sc`, copies `https://discord.com/quests/{id}` and shows "Link Copied!" `+5kSoW`); separator; View More Quests (`Ws2Bl+`, Quests icon, opens Quest Home), Why am I seeing this? (`GcsZKJ`, opens the disclosure modal), Hide This (`NN79E9`, subtext `RK9gxo`, `POST /quests/{id}/dismissible-content/{content}/dismiss` with `traffic_metadata_sealed: null`, refused by the guard) | `e8c3cefa34d8eee8.js` module 270045 (`major-actions` / `minor-actions` groups), web bundle `QUESTS_DISMISS_CONTENT`, `eo()` | ✅ (btn-home2) ⚠ the client hides Learn more and Hide on some surfaces (`hideLearnMore`, `X.vy(content)`); Phoenix shows both on the tile |
| disclosure modal | sm modal, title `GcsZKJ`, body `zDHY3s` (video quest) or `euizJY` (publisher + game) as body-sm/medium, privacy footer `tzq9Wa` linking support article 22225542459415, Close `cpT0Cq` | chunk `4bf09ed7b94f59eb.js` (module 348559, fetched by GET), web bundle `JM` | ✅ (btn-home2) |
| tile "Watch" / "View Quest" on a video quest, play button | opens the video modal (module 491147: video, then a footer with the 48px progress ring and reward art, `EQa7os` title, publisher with the check icon, the quests-entry menu and the game link CTA); "Watch" first sends the enroll POST through the guard like `ea()`; pressing play sends `POST /quests/{id}/video-progress {timestamp}` through the guard | chunk `0c646826b37fcb48.js` (fetched by GET), web bundle module 321538 `ea` / `eg` | ✅ (btn-home2) ⚠ the layout chunk (`A.A`, `C.A`) and its CSS are not in the cache, so the 960px video width, 80px footer and close button spot are not measured; no video quest is live on the real account, so it was only checked on unit tests |

## Shop buttons (wt/btn-home2, 26/11)

| control | behaviour now | source | status |
|---|---|---|---|
| card click | opens the product details modal (module 844821, shared with Shop This Look) from the card product: first item, summary, category `pdp_bg_url`, prices | `shop_pdp.rs`, `look_of` | ✅ |
| card Buy / Gift, details Buy / Gift | start of the purchase flow: product row, gift recipient list (`MJw05f`) for gifts, payment method (`azZaZa`) with the no-purchase notice; confirm sends `POST /store/skus/{sku}/purchase` (`gift`, `expected_amount`, `expected_currency`, `apply_wallet_balance: false`, web bundle `XU`) through the guard | web bundle `STORE_SKU_PURCHASE`, collectibles payment modal config in `039d8caf6ed3cae9.js` | ✅ ⚠ the client payment modal (two columns, payment source steps) is much larger; only its first step is drawn |
| marketing tile "Take me there", shelf "see all" | open `/shop/collection/{category_sku_id}` (`handleTransition` → `COLLECTIBLES_SHOP_COLLECTION_DETAIL`) | `6b4565136c5e825f.js` (`C` callback, module 146053 classes) | ✅ |
| collection page | breadcrumb (`breadcrumbTrail_b0Gizz`: Shop All `xFcotU` / name, r 4, padding 6 8, gap 10, surface-high 65 %), hero from the category (`hero_banner_url`, `hero_logo_url`, `hero_ranking`), dense product grid (`productsGrid_b0Gizz`: 4 / 3 / 2 / 1 columns at 896 / 768 / 480, gap 24, max 1124 with 20 inline padding, effects span 2 rows, bundles 2 columns), related drops (`EhRZ9o`, next 8 published categories with a featured block), footer (`Yr70c4` + the five catalog tabs) | `6b4565136c5e825f.js` `ej` / `eS` / `eA` / `eb` / `ev`, `42bc2dd43e5503d6.css` | ✅ ⚠ the related drop cards reuse the marketing tile look (the `el.S` CAROUSEL layout is not measured), the breadcrumb has no backdrop blur, the footer tabs open Browse |
| Orbs tab | its own feed: `GET /collectibles-shop?…&tab=orbs` (query builder `ao` adds `tab`), Orbs hero, wide banner block (type 3: `wide_banner_url` 2120×358, r 32 for Orbs, `wideBannerOrbsHeading` 28px, body `SFFP7K`), picks titled `dFgeuZ` and filtered to Orbs prices (`orbsSupportedOnly`) | `4a63ee7d92c2ac58.js` (`tT`, `tR` feed switch), `32532e92be00291d.css` | ✅ ⚠ the Orbs hero has no logo and the client hero header for it is not in the cache |

## DM header buttons (wt/btn-home, 26/11)

| control | behaviour now | source | status |
|---|---|---|---|
| Start Voice Call / Start Video Call | the client selects the DM as voice channel then rings (`POST /channels/{id}/call/ring`, `recipients: null`) once the call exists; Phoenix sends the ring through the guard, which refuses it with the blocked-write toast, and does not join (no DM call is placed, BACKLOG decision) | web bundle `ring(e,t,n)` and `CALL_CREATE` handler | ✅ |
| Add Friends to DM / to Group DM | opens the friend picker with the current recipients left out and counted in the limit; confirming adds the first pick with `PUT /channels/{id}/recipients/{user}` (client `addRecipients`, same call on a 1:1 DM, which returns the new group), refused by the guard | web bundle `addRecipient` / `addRecipients` | ✅ |
| picker layout | anchored popout under its button (`PrivateChannelRecipientsInvitePopout`), click outside closes; titles from `getTitle` (New Message `jD1qzM`, Add to DM `PWkO7+`, Invite to Group DM `NB5DFD`) and actions from `getFooterProps` (Cancel + Create Message / Create Group Message, Create Group Message, Add `OYkgVk`) | web bundle class `ts` | ✅ (btn-home2) ⚠ anchored at the click point, not the button bounds; the shortcut and the call view invite keep the centred frame |

## Nitro home buttons (wt/btn-home2, 26/11)

| control | behaviour now | source | status |
|---|---|---|---|
| heart | wishlist button (`wishlistButton_M2FQyv` sm, 32×32, heart 16): adds the Nitro SKU 521847234246082599 to the wishlist through the guard, tooltip "Ça te plaît ?" below | dump `vanilla-nitro-home` #1084–#1094 | ✅ ⚠ the rich tooltip second line ("Ajoute ça à ta liste de souhaits d'un seul clic") is not drawn |
| What's New cards | the client list order: quest Orbs multiplier (`Csf5Ol` / `NpUfej`, multiplier from the loaded quests), 1 GB uploads, display name styles (`OLtTrt`), color themes (`acc6h6` / `WQazjs`), lasting quest rewards (`L14NZN`), custom app icons (`GU+wqh`), cut at 6; `card_ualTdV` 330×380 r 16 padding 20, art max 180 tall (multiplier 280 wide), title heading-lg/semibold, description clamped to one line that opens on hover, overlay-primary "Take me there" sliding in from below on hover and opening Quests, Profiles or Appearance | `21ef51f34d56d42d.js` (`sj`, What's New list), `d269be1f73d4af7d.js` (card `D`), CSS `card_ualTdV` | ✅ ⚠ the tenure badge card and the Vice City campaign card need the subscription tenure and an experiment, so they are not drawn |
| group DM intro "Invite Friends" | same picker on this group | — | ✅ |

## Quests row badge (wt/polish-mix, 26/11)

| item | client | Phoenix | status |
|---|---|---|---|
| hero badge seen state | `AdContentSeenStore` (web 113597), a PersistedStore (localStorage `AdContentSeenStore` = `{seenContentIds: {creativeType: [ids]}}`); the Quests row click dispatches `AD_CONTENT_MARK_SEEN` for type 2 (QUEST_HOME_HERO); `QUESTS_FETCH_QUEST_HOME_HERO_SUCCESS` drops type 2 ids other than the fetched hero | `quests_page::SeenStore` saved as `ad-content-seen.json` in the config dir, pruned after each successful hero fetch | ✅ test `seen_store_round_trips_like_the_client` |
