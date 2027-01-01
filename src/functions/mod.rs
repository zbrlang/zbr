#![allow(non_snake_case)]

pub mod actions;
pub mod argtools;
pub mod monetization;
pub mod audit;
pub mod blacklists;
pub mod bot;
pub mod channels;
pub mod components;
pub mod componentsV2;
pub mod context;
pub mod control;
pub mod cooldown;
pub mod embeds;
pub mod emojis;
pub mod errors;
pub mod events;
pub mod forums;
pub mod http;
pub mod id;
pub mod invites;
pub mod json;
pub mod loops;
pub mod math;
pub mod message;
pub mod moderation;
pub mod onboarding;
pub mod permissions;
pub mod polls;
pub mod random;
pub mod reactions;
pub mod roles;
pub mod schedule;
pub mod servers;
pub mod soundboard;
pub mod stage;
pub mod stickers;
pub mod string;
pub mod templates;
pub mod textsplit;
pub mod threads;
pub mod time;
pub mod users;
pub mod variables;
pub mod voice;
pub mod webhooks;

pub mod ai;
pub mod automod;
pub mod utility;

use crate::context::FnMeta;
use crate::context::FnOutput;
use std::collections::HashMap;

pub const MAX_TEXT: usize = 100_000;

pub const RUNTIME_FUNCTIONS: &[&str] = &[
    "if", "tryRun", "delay", "repeat", "forSplit", "forJson", "forRange", "whileLoop", "switch", "async",
    "await", "alias", "eval",
];

fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut previous: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut current = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            let cost = if ca == cb { 0 } else { 1 };
            current.push(
                (previous[j] + cost)
                    .min(previous[j + 1] + 1)
                    .min(current[j] + 1),
            );
        }
        previous = current;
    }
    previous[b.len()]
}

pub fn suggest(name: &str, registry: &HashMap<String, FnMeta>) -> Option<String> {
    let name = name.trim_start_matches('Z');
    let lowered = name.to_lowercase();
    let limit = (name.chars().count() / 3).clamp(1, 3);

    let mut best: Option<(usize, &str)> = None;
    for candidate in registry
        .keys()
        .map(|k| k.as_str())
        .chain(RUNTIME_FUNCTIONS.iter().copied())
    {
        let distance = if candidate.to_lowercase() == lowered {
            0
        } else {
            edit_distance(&lowered, &candidate.to_lowercase())
        };
        if distance <= limit
            && best.map_or(true, |(d, c)| {
                distance < d || (distance == d && candidate < c)
            })
        {
            best = Some((distance, candidate));
        }
    }
    best.map(|(_, candidate)| candidate.to_string())
}

pub fn register(registry: &mut HashMap<String, FnMeta>) {
    // context
    registry.insert(
        "username".to_string(),
        FnMeta {
            func: users::username::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "message".to_string(),
        FnMeta {
            func: context::message::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "option".to_string(),
        FnMeta {
            func: context::option::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "type".to_string(),
        FnMeta {
            func: context::r#type::run,
            min_args: 1,
            max_args: 1,
        },
    );

    // id
    registry.insert(
        "userID".to_string(),
        FnMeta {
            func: id::userID::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "channelID".to_string(),
        FnMeta {
            func: id::channelID::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "guildID".to_string(),
        FnMeta {
            func: id::guildID::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "roleID".to_string(),
        FnMeta {
            func: id::roleID::run,
            min_args: 0,
            max_args: 1,
        },
    );

    // time
    registry.insert(
        "time".to_string(),
        FnMeta {
            func: time::time::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "timeFormat".to_string(),
        FnMeta {
            func: time::timeFormat::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "relativeTime".to_string(),
        FnMeta {
            func: time::relativeTime::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "date".to_string(),
        FnMeta {
            func: time::date::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "day".to_string(),
        FnMeta {
            func: time::day::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "month".to_string(),
        FnMeta {
            func: time::month::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "year".to_string(),
        FnMeta {
            func: time::year::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "hour".to_string(),
        FnMeta {
            func: time::hour::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "minute".to_string(),
        FnMeta {
            func: time::minute::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "second".to_string(),
        FnMeta {
            func: time::second::run,
            min_args: 0,
            max_args: 0,
        },
    );

    // permissions
    registry.insert(
        "checkUserPerms".to_string(),
        FnMeta {
            func: permissions::checkUserPerms::run,
            min_args: 2,
            max_args: 50,
        },
    );
    registry.insert(
        "ignoreChannels".to_string(),
        FnMeta {
            func: permissions::ignoreChannels::run,
            min_args: 1,
            max_args: 50,
        },
    );
    registry.insert(
        "onlyAdmin".to_string(),
        FnMeta {
            func: permissions::onlyAdmin::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "onlyBotChannelPerms".to_string(),
        FnMeta {
            func: permissions::onlyBotChannelPerms::run,
            min_args: 2,
            max_args: 50,
        },
    );
    registry.insert(
        "onlyBotPerms".to_string(),
        FnMeta {
            func: permissions::onlyBotPerms::run,
            min_args: 1,
            max_args: 50,
        },
    );
    registry.insert(
        "onlyForCategories".to_string(),
        FnMeta {
            func: permissions::onlyForCategories::run,
            min_args: 1,
            max_args: 50,
        },
    );
    registry.insert(
        "onlyForChannels".to_string(),
        FnMeta {
            func: permissions::onlyForChannels::run,
            min_args: 1,
            max_args: 50,
        },
    );
    registry.insert(
        "onlyForIDs".to_string(),
        FnMeta {
            func: permissions::onlyForIDs::run,
            min_args: 1,
            max_args: 50,
        },
    );
    registry.insert(
        "onlyForRoles".to_string(),
        FnMeta {
            func: permissions::onlyForRoles::run,
            min_args: 1,
            max_args: 50,
        },
    );
    registry.insert(
        "onlyForRoleIDs".to_string(),
        FnMeta {
            func: permissions::onlyForRoleIDs::run,
            min_args: 1,
            max_args: 50,
        },
    );
    registry.insert(
        "onlyForServers".to_string(),
        FnMeta {
            func: permissions::onlyForServers::run,
            min_args: 1,
            max_args: 50,
        },
    );
    registry.insert(
        "onlyForUsers".to_string(),
        FnMeta {
            func: permissions::onlyForUsers::run,
            min_args: 1,
            max_args: 50,
        },
    );
    registry.insert(
        "onlyNSFW".to_string(),
        FnMeta {
            func: permissions::onlyNSFW::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "onlyPerms".to_string(),
        FnMeta {
            func: permissions::onlyPerms::run,
            min_args: 1,
            max_args: 50,
        },
    );
    registry.insert(
        "onlyIfMessageContains".to_string(),
        FnMeta {
            func: permissions::onlyIfMessageContains::run,
            min_args: 3,
            max_args: 100,
        },
    );

    // textsplit
    registry.insert(
        "textSplit".to_string(),
        FnMeta {
            func: textsplit::textSplit::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "listReverse".to_string(),
        FnMeta {
            func: textsplit::listReverse::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "listShuffle".to_string(),
        FnMeta {
            func: textsplit::listShuffle::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "splitText".to_string(),
        FnMeta {
            func: textsplit::splitText::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "getTextSplitIndex".to_string(),
        FnMeta {
            func: textsplit::getTextSplitIndex::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "getTextSplitLength".to_string(),
        FnMeta {
            func: textsplit::getTextSplitLength::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "joinSplitText".to_string(),
        FnMeta {
            func: textsplit::joinSplitText::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "removeSplitTextElement".to_string(),
        FnMeta {
            func: textsplit::removeSplitTextElement::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "editSplitText".to_string(),
        FnMeta {
            func: textsplit::editSplitText::run,
            min_args: 2,
            max_args: 2,
        },
    );

    // string
    registry.insert(
        "lowercase".to_string(),
        FnMeta {
            func: string::lowercase::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "uppercase".to_string(),
        FnMeta {
            func: string::uppercase::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "charCount".to_string(),
        FnMeta {
            func: string::charCount::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "linesCount".to_string(),
        FnMeta {
            func: string::linesCount::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "numberSeparator".to_string(),
        FnMeta {
            func: string::numberSeparator::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "cropText".to_string(),
        FnMeta {
            func: string::cropText::run,
            min_args: 3,
            max_args: 3,
        },
    );
    registry.insert(
        "replaceText".to_string(),
        FnMeta {
            func: string::replaceText::run,
            min_args: 3,
            max_args: 4,
        },
    );
    registry.insert(
        "spliceText".to_string(),
        FnMeta {
            func: string::spliceText::run,
            min_args: 4,
            max_args: 4,
        },
    );
    registry.insert(
        "titlecase".to_string(),
        FnMeta {
            func: string::titlecase::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "trimContent".to_string(),
        FnMeta {
            func: string::trimContent::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "trimSpace".to_string(),
        FnMeta {
            func: string::trimSpace::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "url".to_string(),
        FnMeta {
            func: string::url::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "byteCount".to_string(),
        FnMeta {
            func: string::byteCount::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "argCount".to_string(),
        FnMeta {
            func: string::argCount::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "checkContains".to_string(),
        FnMeta {
            func: string::checkContains::run,
            min_args: 2,
            max_args: 100,
        },
    );
    registry.insert(
        "removeLinks".to_string(),
        FnMeta {
            func: string::removeLinks::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "fuzzyMatch".to_string(),
        FnMeta {
            func: string::fuzzyMatch::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "snakeCase".to_string(),
        FnMeta {
            func: string::snakeCase::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "camelCase".to_string(),
        FnMeta {
            func: string::camelCase::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "pascalCase".to_string(),
        FnMeta {
            func: string::pascalCase::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "kebabCase".to_string(),
        FnMeta {
            func: string::kebabCase::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "pad".to_string(),
        FnMeta {
            func: string::pad::run,
            min_args: 2,
            max_args: 4,
        },
    );
    registry.insert(
        "roman".to_string(),
        FnMeta {
            func: string::roman::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "censor".to_string(),
        FnMeta {
            func: string::censor::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "clean".to_string(),
        FnMeta {
            func: string::clean::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "extract".to_string(),
        FnMeta {
            func: string::extract::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "repeatText".to_string(),
        FnMeta {
            func: string::repeatText::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "reverseText".to_string(),
        FnMeta {
            func: string::reverseText::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "randomCase".to_string(),
        FnMeta {
            func: string::randomCase::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "wordCount".to_string(),
        FnMeta {
            func: string::wordCount::run,
            min_args: 1,
            max_args: 1,
        },
    );

    // math
    registry.insert(
        "sum".to_string(),
        FnMeta {
            func: math::add::run,
            min_args: 2,
            max_args: 100,
        },
    );
    registry.insert(
        "sub".to_string(),
        FnMeta {
            func: math::sub::run,
            min_args: 2,
            max_args: 100,
        },
    );
    registry.insert(
        "div".to_string(),
        FnMeta {
            func: math::div::run,
            min_args: 2,
            max_args: 100,
        },
    );
    registry.insert(
        "multi".to_string(),
        FnMeta {
            func: math::multi::run,
            min_args: 2,
            max_args: 100,
        },
    );
    registry.insert(
        "calculate".to_string(),
        FnMeta {
            func: math::calculate::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "ceil".to_string(),
        FnMeta {
            func: math::ceil::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "floor".to_string(),
        FnMeta {
            func: math::floor::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "max".to_string(),
        FnMeta {
            func: math::max::run,
            min_args: 2,
            max_args: 100,
        },
    );
    registry.insert(
        "clamp".to_string(),
        FnMeta {
            func: math::clamp::run,
            min_args: 3,
            max_args: 3,
        },
    );
    registry.insert(
        "lerp".to_string(),
        FnMeta {
            func: math::lerp::run,
            min_args: 3,
            max_args: 3,
        },
    );
    registry.insert(
        "listMath".to_string(),
        FnMeta {
            func: math::listMath::run,
            min_args: 3,
            max_args: 3,
        },
    );
    registry.insert(
        "baseConvert".to_string(),
        FnMeta {
            func: math::baseConvert::run,
            min_args: 3,
            max_args: 3,
        },
    );
    registry.insert(
        "abbreviate".to_string(),
        FnMeta {
            func: math::abbreviate::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "truncate".to_string(),
        FnMeta {
            func: math::truncate::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "percent".to_string(),
        FnMeta {
            func: math::percent::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "gcd".to_string(),
        FnMeta {
            func: math::gcd::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "lcm".to_string(),
        FnMeta {
            func: math::lcm::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "factorial".to_string(),
        FnMeta {
            func: math::factorial::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "hypot".to_string(),
        FnMeta {
            func: math::hypot::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "root".to_string(),
        FnMeta {
            func: math::root::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "hexToDecimal".to_string(),
        FnMeta {
            func: math::hexToDecimal::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "decimalToHex".to_string(),
        FnMeta {
            func: math::decimalToHex::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "financial".to_string(),
        FnMeta {
            func: math::financial::run,
            min_args: 1,
            max_args: 3,
        },
    );
    registry.insert(
        "bitWise".to_string(),
        FnMeta {
            func: math::bitWise::run,
            min_args: 3,
            max_args: 3,
        },
    );

    // random
    registry.insert(
        "random".to_string(),
        FnMeta {
            func: random::random::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "colorRandom".to_string(),
        FnMeta {
            func: random::colorRandom::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "dice".to_string(),
        FnMeta {
            func: random::dice::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "weightedRandom".to_string(),
        FnMeta {
            func: random::weightedRandom::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "randomCategoryID".to_string(),
        FnMeta {
            func: random::randomCategoryID::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "randomChannelID".to_string(),
        FnMeta {
            func: random::randomChannelID::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "randomGuildID".to_string(),
        FnMeta {
            func: random::randomGuildID::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "randomMention".to_string(),
        FnMeta {
            func: random::randomMention::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "randomRoleID".to_string(),
        FnMeta {
            func: random::randomRoleID::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "randomString".to_string(),
        FnMeta {
            func: random::randomString::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "randomText".to_string(),
        FnMeta {
            func: random::randomText::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "randomUser".to_string(),
        FnMeta {
            func: random::randomUser::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "randomUserID".to_string(),
        FnMeta {
            func: random::randomUserID::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "min".to_string(),
        FnMeta {
            func: math::min::run,
            min_args: 2,
            max_args: 100,
        },
    );
    registry.insert(
        "modulo".to_string(),
        FnMeta {
            func: math::modulo::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "sqrt".to_string(),
        FnMeta {
            func: math::sqrt::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "sort".to_string(),
        FnMeta {
            func: math::sort::run,
            min_args: 5,
            max_args: 103,
        },
    );

    // control
    registry.insert(
        "if".to_string(),
        FnMeta {
            func: control::zif::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "not".to_string(),
        FnMeta {
            func: control::not::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "checkCondition".to_string(),
        FnMeta {
            func: control::checkCondition::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "onlyIf".to_string(),
        FnMeta {
            func: control::onlyIf::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "argsCheck".to_string(),
        FnMeta {
            func: control::argsCheck::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "isBoolean".to_string(),
        FnMeta {
            func: control::isBoolean::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "isInteger".to_string(),
        FnMeta {
            func: control::isInteger::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "isEven".to_string(),
        FnMeta {
            func: control::isEven::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "isOdd".to_string(),
        FnMeta {
            func: control::isOdd::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "isNumber".to_string(),
        FnMeta {
            func: control::isNumber::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "isSlash".to_string(),
        FnMeta {
            func: control::isSlash::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "isValidHex".to_string(),
        FnMeta {
            func: control::isValidHex::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "stop".to_string(),
        FnMeta {
            func: errors::stop::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "error".to_string(),
        FnMeta {
            func: errors::error::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "suppressErrors".to_string(),
        FnMeta {
            func: errors::suppressErrors::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "tryRun".to_string(),
        FnMeta {
            func: errors::tryRun::run,
            min_args: 1,
            max_args: 2,
        },
    );

    registry.insert(
        "messageV2".to_string(),
        FnMeta {
            func: componentsV2::messageV2::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "container".to_string(),
        FnMeta {
            func: componentsV2::container::run,
            min_args: 2,
            max_args: 100,
        },
    );
    registry.insert(
        "textDisplay".to_string(),
        FnMeta {
            func: componentsV2::textDisplay::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "separator".to_string(),
        FnMeta {
            func: componentsV2::separator::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "section".to_string(),
        FnMeta {
            func: componentsV2::section::run,
            min_args: 2,
            max_args: 4,
        },
    );
    registry.insert(
        "thumbnailV2".to_string(),
        FnMeta {
            func: componentsV2::thumbnailV2::run,
            min_args: 1,
            max_args: 3,
        },
    );
    registry.insert(
        "mediaGallery".to_string(),
        FnMeta {
            func: componentsV2::mediaGallery::run,
            min_args: 1,
            max_args: 10,
        },
    );
    registry.insert(
        "mediaItem".to_string(),
        FnMeta {
            func: componentsV2::mediaItem::run,
            min_args: 1,
            max_args: 3,
        },
    );
    registry.insert(
        "actionRow".to_string(),
        FnMeta {
            func: componentsV2::actionRow::run,
            min_args: 1,
            max_args: 5,
        },
    );
    registry.insert(
        "buttonV2".to_string(),
        FnMeta {
            func: componentsV2::buttonV2::run,
            min_args: 1,
            max_args: 5,
        },
    );
    registry.insert(
        "selectV2".to_string(),
        FnMeta {
            func: componentsV2::selectV2::run,
            min_args: 6,
            max_args: 30,
        },
    );
    registry.insert(
        "selectOptionV2".to_string(),
        FnMeta {
            func: componentsV2::selectOptionV2::run,
            min_args: 2,
            max_args: 5,
        },
    );
    registry.insert(
        "userSelectV2".to_string(),
        FnMeta {
            func: componentsV2::userSelectV2::run,
            min_args: 1,
            max_args: 5,
        },
    );
    registry.insert(
        "roleSelectV2".to_string(),
        FnMeta {
            func: componentsV2::roleSelectV2::run,
            min_args: 1,
            max_args: 5,
        },
    );
    registry.insert(
        "mentionableSelectV2".to_string(),
        FnMeta {
            func: componentsV2::mentionableSelectV2::run,
            min_args: 1,
            max_args: 5,
        },
    );
    registry.insert(
        "sendV2".to_string(),
        FnMeta {
            func: componentsV2::sendV2::run,
            min_args: 3,
            max_args: 100,
        },
    );
    registry.insert(
        "editV2".to_string(),
        FnMeta {
            func: componentsV2::editV2::run,
            min_args: 3,
            max_args: 100,
        },
    );

    registry.insert(
        "scheduleCron".to_string(),
        FnMeta {
            func: schedule::scheduleCron::run,
            min_args: 2,
            max_args: 4,
        },
    );
    registry.insert(
        "scheduleEvery".to_string(),
        FnMeta {
            func: schedule::scheduleEvery::run,
            min_args: 2,
            max_args: 4,
        },
    );
    registry.insert(
        "scheduleOnce".to_string(),
        FnMeta {
            func: schedule::scheduleOnce::run,
            min_args: 2,
            max_args: 4,
        },
    );
    registry.insert(
        "schedulePause".to_string(),
        FnMeta {
            func: schedule::schedulePause::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "scheduleResume".to_string(),
        FnMeta {
            func: schedule::scheduleResume::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "scheduleData".to_string(),
        FnMeta {
            func: schedule::scheduleData::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "scheduleCancel".to_string(),
        FnMeta {
            func: schedule::scheduleCancel::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "scheduleExists".to_string(),
        FnMeta {
            func: schedule::scheduleExists::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "scheduleList".to_string(),
        FnMeta {
            func: schedule::scheduleList::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "scheduleNext".to_string(),
        FnMeta {
            func: schedule::scheduleNext::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "scheduleName".to_string(),
        FnMeta {
            func: schedule::scheduleName::run,
            min_args: 0,
            max_args: 0,
        },
    );

    // cooldown
    registry.insert(
        "cooldown".to_string(),
        FnMeta {
            func: cooldown::cooldown::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "serverCooldown".to_string(),
        FnMeta {
            func: cooldown::serverCooldown::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "globalCooldown".to_string(),
        FnMeta {
            func: cooldown::globalCooldown::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "getCooldown".to_string(),
        FnMeta {
            func: cooldown::getCooldown::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "changeCooldownTime".to_string(),
        FnMeta {
            func: cooldown::changeCooldownTime::run,
            min_args: 4,
            max_args: 4,
        },
    );

    // emojis
    registry.insert(
        "addEmoji".to_string(),
        FnMeta {
            func: emojis::addEmoji::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "customEmoji".to_string(),
        FnMeta {
            func: emojis::customEmoji::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "emoteCount".to_string(),
        FnMeta {
            func: emojis::emoteCount::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "emojiExists".to_string(),
        FnMeta {
            func: emojis::emojiExists::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "emojiName".to_string(),
        FnMeta {
            func: emojis::emojiName::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "isEmojiAnimated".to_string(),
        FnMeta {
            func: emojis::isEmojiAnimated::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "removeEmoji".to_string(),
        FnMeta {
            func: emojis::removeEmoji::run,
            min_args: 1,
            max_args: 1,
        },
    );

    // reactions
    registry.insert(
        "addReactions".to_string(),
        FnMeta {
            func: reactions::addReactions::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "addCmdReactions".to_string(),
        FnMeta {
            func: reactions::addCmdReactions::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "addMessageReactions".to_string(),
        FnMeta {
            func: reactions::addMessageReactions::run,
            min_args: 3,
            max_args: 102,
        },
    );
    registry.insert(
        "clearReactions".to_string(),
        FnMeta {
            func: reactions::clearReactions::run,
            min_args: 3,
            max_args: 3,
        },
    );
    registry.insert(
        "getReactions".to_string(),
        FnMeta {
            func: reactions::getReactions::run,
            min_args: 4,
            max_args: 4,
        },
    );
    registry.insert(
        "userReacted".to_string(),
        FnMeta {
            func: reactions::userReacted::run,
            min_args: 4,
            max_args: 4,
        },
    );

    // blacklists
    registry.insert(
        "blackListIDs".to_string(),
        FnMeta {
            func: blacklists::blackListIDs::run,
            min_args: 1,
            max_args: 50,
        },
    );
    registry.insert(
        "blackListUsers".to_string(),
        FnMeta {
            func: blacklists::blackListUsers::run,
            min_args: 1,
            max_args: 50,
        },
    );
    registry.insert(
        "blackListRoles".to_string(),
        FnMeta {
            func: blacklists::blackListRoles::run,
            min_args: 1,
            max_args: 50,
        },
    );
    registry.insert(
        "blackListRolesIDs".to_string(),
        FnMeta {
            func: blacklists::blackListRolesIDs::run,
            min_args: 1,
            max_args: 50,
        },
    );
    registry.insert(
        "blackListServers".to_string(),
        FnMeta {
            func: blacklists::blackListServers::run,
            min_args: 1,
            max_args: 50,
        },
    );

    // threads
    registry.insert(
        "startThread".to_string(),
        FnMeta {
            func: threads::startThread::run,
            min_args: 2,
            max_args: 6,
        },
    );
    registry.insert(
        "editThread".to_string(),
        FnMeta {
            func: threads::editThread::run,
            min_args: 1,
            max_args: 6,
        },
    );
    registry.insert(
        "threadAddMember".to_string(),
        FnMeta {
            func: threads::threadAddMember::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "threadArchive".to_string(),
        FnMeta {
            func: threads::threadArchive::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "threadArchived".to_string(),
        FnMeta {
            func: threads::threadArchived::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "threadLocked".to_string(),
        FnMeta {
            func: threads::threadLocked::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "threadMessageCount".to_string(),
        FnMeta {
            func: threads::threadMessageCount::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "threadParentID".to_string(),
        FnMeta {
            func: threads::threadParentID::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "threadPin".to_string(),
        FnMeta {
            func: threads::threadPin::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "threadRemoveMember".to_string(),
        FnMeta {
            func: threads::threadRemoveMember::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "threadUnarchive".to_string(),
        FnMeta {
            func: threads::threadUnarchive::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "threadUserCount".to_string(),
        FnMeta {
            func: threads::threadUserCount::run,
            min_args: 1,
            max_args: 1,
        },
    );

    // Time extras
    registry.insert(
        "getTimestamp".to_string(),
        FnMeta {
            func: time::getTimestamp::run,
            min_args: 0,
            max_args: 1,
        },
    );

    // actions
    registry.insert(
        "reply".to_string(),
        FnMeta {
            func: actions::reply::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "sendMessage".to_string(),
        FnMeta {
            func: actions::sendMessage::run,
            min_args: 1,
            max_args: 3,
        },
    );
    registry.insert(
        "replyIn".to_string(),
        FnMeta {
            func: actions::replyIn::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "allowUserMentions".to_string(),
        FnMeta {
            func: context::allowUserMentions::run,
            min_args: 0,
            max_args: 100,
        },
    );
    registry.insert(
        "allowRoleMentions".to_string(),
        FnMeta {
            func: context::allowRoleMentions::run,
            min_args: 0,
            max_args: 100,
        },
    );
    // eval is handled as a special case in Runtime::evaluate — registered here
    // only so arg-count checking fires correctly (0–1 args).
    registry.insert(
        "eval".to_string(),
        FnMeta {
            func: |_, _| FnOutput::Empty,
            min_args: 0,
            max_args: 1,
        },
    );

    registry.insert(
        "alias".to_string(),
        FnMeta {
            func: |_, _| FnOutput::Empty,
            min_args: 2,
            max_args: 2,
        },
    );

    // variables
    registry.insert(
        "getUserVar".to_string(),
        FnMeta {
            func: variables::getUserVar::run,
            min_args: 1,
            max_args: 3,
        },
    );
    registry.insert(
        "setUserVar".to_string(),
        FnMeta {
            func: variables::setUserVar::run,
            min_args: 2,
            max_args: 4,
        },
    );
    registry.insert(
        "getServerVar".to_string(),
        FnMeta {
            func: variables::getServerVar::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "setServerVar".to_string(),
        FnMeta {
            func: variables::setServerVar::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "getChannelVar".to_string(),
        FnMeta {
            func: variables::getChannelVar::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "setChannelVar".to_string(),
        FnMeta {
            func: variables::setChannelVar::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "getVar".to_string(),
        FnMeta {
            func: variables::getVar::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "setVar".to_string(),
        FnMeta {
            func: variables::setVar::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "var".to_string(),
        FnMeta {
            func: variables::var::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "listVar".to_string(),
        FnMeta {
            func: variables::listVar::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "varExists".to_string(),
        FnMeta {
            func: variables::varExists::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "resetUserVar".to_string(),
        FnMeta {
            func: variables::resetUserVar::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "resetServerVar".to_string(),
        FnMeta {
            func: variables::resetServerVar::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "resetChannelVar".to_string(),
        FnMeta {
            func: variables::resetChannelVar::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "varExistError".to_string(),
        FnMeta {
            func: variables::varExistError::run,
            min_args: 2,
            max_args: 2,
        },
    );

    // embeds — all setters take an optional trailing index arg (1-based, default 1)
    registry.insert(
        "title".to_string(),
        FnMeta {
            func: embeds::title::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "titleURL".to_string(),
        FnMeta {
            func: embeds::titleURL::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "description".to_string(),
        FnMeta {
            func: embeds::description::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "color".to_string(),
        FnMeta {
            func: embeds::color::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "footer".to_string(),
        FnMeta {
            func: embeds::footer::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "footerIcon".to_string(),
        FnMeta {
            func: embeds::footerIcon::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "image".to_string(),
        FnMeta {
            func: embeds::image::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "thumbnail".to_string(),
        FnMeta {
            func: embeds::thumbnail::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "author".to_string(),
        FnMeta {
            func: embeds::author::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "authorIcon".to_string(),
        FnMeta {
            func: embeds::authorIcon::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "authorURL".to_string(),
        FnMeta {
            func: embeds::authorURL::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "timestamp".to_string(),
        FnMeta {
            func: embeds::timestamp::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "addField".to_string(),
        FnMeta {
            func: embeds::addField::run,
            min_args: 2,
            max_args: 4,
        },
    );
    registry.insert(
        "sendEmbed".to_string(),
        FnMeta {
            func: embeds::sendEmbed::run,
            min_args: 1,
            max_args: 3,
        },
    );
    registry.insert(
        "editEmbed".to_string(),
        FnMeta {
            func: embeds::editEmbed::run,
            min_args: 1,
            max_args: 3,
        },
    );
    registry.insert(
        "webhookCreate".to_string(),
        FnMeta {
            func: webhooks::webhookCreate::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "webhookDelete".to_string(),
        FnMeta {
            func: webhooks::webhookDelete::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "sendWebhook".to_string(),
        FnMeta {
            func: webhooks::sendWebhook::run,
            min_args: 1,
            max_args: 3,
        },
    );

    // users
    registry.insert(
        "userAvatar".to_string(),
        FnMeta {
            func: users::userAvatar::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "userServerAvatar".to_string(),
        FnMeta {
            func: users::userServerAvatar::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "userBadge".to_string(),
        FnMeta {
            func: users::userBadge::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "userBanner".to_string(),
        FnMeta {
            func: users::userBanner::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "userBannerColor".to_string(),
        FnMeta {
            func: users::userBannerColor::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "userExists".to_string(),
        FnMeta {
            func: users::userExists::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "creationDate".to_string(),
        FnMeta {
            func: users::creationDate::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "userPerms".to_string(),
        FnMeta {
            func: users::userPerms::run,
            min_args: 0,
            max_args: 3,
        },
    );
    registry.insert(
        "changeNickname".to_string(),
        FnMeta {
            func: users::changeNickname::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "displayName".to_string(),
        FnMeta {
            func: users::displayName::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "userActivity".to_string(),
        FnMeta {
            func: users::userActivity::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "slugify".to_string(),
        FnMeta {
            func: string::slugify::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "jsonArrayUnique".to_string(),
        FnMeta {
            func: json::jsonArrayUnique::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "leaderboard".to_string(),
        FnMeta {
            func: variables::leaderboard::run,
            min_args: 1,
            max_args: 3,
        },
    );
    registry.insert(
        "userRank".to_string(),
        FnMeta {
            func: variables::userRank::run,
            min_args: 1,
            max_args: 3,
        },
    );
    registry.insert(
        "hasEntitlement".to_string(),
        FnMeta {
            func: utility::hasEntitlement::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "acronym".to_string(),
        FnMeta {
            func: string::acronym::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "binaryToText".to_string(),
        FnMeta {
            func: string::binaryToText::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "capitalize".to_string(),
        FnMeta {
            func: string::capitalize::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "centerText".to_string(),
        FnMeta {
            func: string::centerText::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "containsAll".to_string(),
        FnMeta {
            func: string::containsAll::run,
            min_args: 2,
            max_args: 100,
        },
    );
    registry.insert(
        "containsAny".to_string(),
        FnMeta {
            func: string::containsAny::run,
            min_args: 2,
            max_args: 100,
        },
    );
    registry.insert(
        "countOccurrences".to_string(),
        FnMeta {
            func: string::countOccurrences::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "countURLs".to_string(),
        FnMeta {
            func: string::countURLs::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "escapeMarkdown".to_string(),
        FnMeta {
            func: string::escapeMarkdown::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "escapeRegex".to_string(),
        FnMeta {
            func: string::escapeRegex::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "extractID".to_string(),
        FnMeta {
            func: string::extractID::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "extractURLs".to_string(),
        FnMeta {
            func: string::extractURLs::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "findNumbers".to_string(),
        FnMeta {
            func: string::findNumbers::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "morse".to_string(),
        FnMeta {
            func: string::morse::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "fromMorse".to_string(),
        FnMeta {
            func: string::fromMorse::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "hash".to_string(),
        FnMeta {
            func: string::hash::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "htmlEscape".to_string(),
        FnMeta {
            func: string::htmlEscape::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "htmlUnescape".to_string(),
        FnMeta {
            func: string::htmlUnescape::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "isAlpha".to_string(),
        FnMeta {
            func: string::isAlpha::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "isLower".to_string(),
        FnMeta {
            func: string::isLower::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "isUpper".to_string(),
        FnMeta {
            func: string::isUpper::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "isNumeric".to_string(),
        FnMeta {
            func: string::isNumeric::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "isPalindrome".to_string(),
        FnMeta {
            func: string::isPalindrome::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "isUUID".to_string(),
        FnMeta {
            func: string::isUUID::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "isValidURL".to_string(),
        FnMeta {
            func: string::isValidURL::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "jumpLink".to_string(),
        FnMeta {
            func: string::jumpLink::run,
            min_args: 3,
            max_args: 3,
        },
    );
    registry.insert(
        "leetSpeak".to_string(),
        FnMeta {
            func: string::leetSpeak::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "letterEmojis".to_string(),
        FnMeta {
            func: string::letterEmojis::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "levenshtein".to_string(),
        FnMeta {
            func: string::levenshtein::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "mention".to_string(),
        FnMeta {
            func: string::mention::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "nthWord".to_string(),
        FnMeta {
            func: string::nthWord::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "parseEmoji".to_string(),
        FnMeta {
            func: string::parseEmoji::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "removeAccents".to_string(),
        FnMeta {
            func: string::removeAccents::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "removeEmojis".to_string(),
        FnMeta {
            func: string::removeEmojis::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "rot13".to_string(),
        FnMeta {
            func: string::rot13::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "sentences".to_string(),
        FnMeta {
            func: string::sentences::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "similarity".to_string(),
        FnMeta {
            func: string::similarity::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "stripMarkdown".to_string(),
        FnMeta {
            func: string::stripMarkdown::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "swapCase".to_string(),
        FnMeta {
            func: string::swapCase::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "textBetween".to_string(),
        FnMeta {
            func: string::textBetween::run,
            min_args: 3,
            max_args: 3,
        },
    );
    registry.insert(
        "textToBinary".to_string(),
        FnMeta {
            func: string::textToBinary::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "truncateWords".to_string(),
        FnMeta {
            func: string::truncateWords::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "urlDecode".to_string(),
        FnMeta {
            func: string::urlDecode::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "urlEncode".to_string(),
        FnMeta {
            func: string::urlEncode::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "vowelCount".to_string(),
        FnMeta {
            func: string::vowelCount::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "wrapText".to_string(),
        FnMeta {
            func: string::wrapText::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "zalgo".to_string(),
        FnMeta {
            func: string::zalgo::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "listAverage".to_string(),
        FnMeta {
            func: textsplit::listAverage::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "listSum".to_string(),
        FnMeta {
            func: textsplit::listSum::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "listMin".to_string(),
        FnMeta {
            func: textsplit::listMin::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "listMax".to_string(),
        FnMeta {
            func: textsplit::listMax::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "listChunk".to_string(),
        FnMeta {
            func: textsplit::listChunk::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "listContains".to_string(),
        FnMeta {
            func: textsplit::listContains::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "listIndexOf".to_string(),
        FnMeta {
            func: textsplit::listIndexOf::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "listInsert".to_string(),
        FnMeta {
            func: textsplit::listInsert::run,
            min_args: 3,
            max_args: 4,
        },
    );
    registry.insert(
        "listRemove".to_string(),
        FnMeta {
            func: textsplit::listRemove::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "listSample".to_string(),
        FnMeta {
            func: textsplit::listSample::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "listSlice".to_string(),
        FnMeta {
            func: textsplit::listSlice::run,
            min_args: 2,
            max_args: 4,
        },
    );
    registry.insert(
        "listSort".to_string(),
        FnMeta {
            func: textsplit::listSort::run,
            min_args: 0,
            max_args: 3,
        },
    );
    registry.insert(
        "listUnique".to_string(),
        FnMeta {
            func: textsplit::listUnique::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "listDifference".to_string(),
        FnMeta {
            func: textsplit::listDifference::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "listIntersection".to_string(),
        FnMeta {
            func: textsplit::listIntersection::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "jsonArrayChunk".to_string(),
        FnMeta {
            func: json::jsonArrayChunk::run,
            min_args: 2,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonArrayContains".to_string(),
        FnMeta {
            func: json::jsonArrayContains::run,
            min_args: 2,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonArrayFilter".to_string(),
        FnMeta {
            func: json::jsonArrayFilter::run,
            min_args: 3,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonArrayFind".to_string(),
        FnMeta {
            func: json::jsonArrayFind::run,
            min_args: 3,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonArrayFindIndex".to_string(),
        FnMeta {
            func: json::jsonArrayFindIndex::run,
            min_args: 2,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonArrayFlatten".to_string(),
        FnMeta {
            func: json::jsonArrayFlatten::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonArrayInsert".to_string(),
        FnMeta {
            func: json::jsonArrayInsert::run,
            min_args: 2,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonArrayMax".to_string(),
        FnMeta {
            func: json::jsonArrayMax::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonArrayMin".to_string(),
        FnMeta {
            func: json::jsonArrayMin::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonArraySum".to_string(),
        FnMeta {
            func: json::jsonArraySum::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonArrayRandom".to_string(),
        FnMeta {
            func: json::jsonArrayRandom::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonArrayRemove".to_string(),
        FnMeta {
            func: json::jsonArrayRemove::run,
            min_args: 2,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonArrayShuffle".to_string(),
        FnMeta {
            func: json::jsonArrayShuffle::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonArraySlice".to_string(),
        FnMeta {
            func: json::jsonArraySlice::run,
            min_args: 2,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonArrayUpdate".to_string(),
        FnMeta {
            func: json::jsonArrayUpdate::run,
            min_args: 3,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonArrayUpsert".to_string(),
        FnMeta {
            func: json::jsonArrayUpsert::run,
            min_args: 3,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonKeys".to_string(),
        FnMeta {
            func: json::jsonKeys::run,
            min_args: 0,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonValues".to_string(),
        FnMeta {
            func: json::jsonValues::run,
            min_args: 0,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonLength".to_string(),
        FnMeta {
            func: json::jsonLength::run,
            min_args: 0,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonType".to_string(),
        FnMeta {
            func: json::jsonType::run,
            min_args: 0,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonValidate".to_string(),
        FnMeta {
            func: json::jsonValidate::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "jsonQuery".to_string(),
        FnMeta {
            func: json::jsonQuery::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "average".to_string(),
        FnMeta {
            func: math::average::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "median".to_string(),
        FnMeta {
            func: math::median::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "variance".to_string(),
        FnMeta {
            func: math::variance::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "stddev".to_string(),
        FnMeta {
            func: math::stddev::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "sine".to_string(),
        FnMeta {
            func: math::sine::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "cosine".to_string(),
        FnMeta {
            func: math::cosine::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "tangent".to_string(),
        FnMeta {
            func: math::tangent::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "degrees".to_string(),
        FnMeta {
            func: math::degrees::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "radians".to_string(),
        FnMeta {
            func: math::radians::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "exp".to_string(),
        FnMeta {
            func: math::exp::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "log10".to_string(),
        FnMeta {
            func: math::log10::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "logarithm".to_string(),
        FnMeta {
            func: math::logarithm::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "mathConstant".to_string(),
        FnMeta {
            func: math::mathConstant::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "sign".to_string(),
        FnMeta {
            func: math::sign::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "fibonacci".to_string(),
        FnMeta {
            func: math::fibonacci::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "combinations".to_string(),
        FnMeta {
            func: math::combinations::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "permutations".to_string(),
        FnMeta {
            func: math::permutations::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "digitSum".to_string(),
        FnMeta {
            func: math::digitSum::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "distance2D".to_string(),
        FnMeta {
            func: math::distance2D::run,
            min_args: 4,
            max_args: 4,
        },
    );
    registry.insert(
        "formatExponential".to_string(),
        FnMeta {
            func: math::formatExponential::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "toBinary".to_string(),
        FnMeta {
            func: math::toBinary::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "fromBinary".to_string(),
        FnMeta {
            func: math::fromBinary::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "isPrime".to_string(),
        FnMeta {
            func: math::isPrime::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "mapRange".to_string(),
        FnMeta {
            func: math::mapRange::run,
            min_args: 5,
            max_args: 5,
        },
    );
    registry.insert(
        "numberToWords".to_string(),
        FnMeta {
            func: math::numberToWords::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "randomNormal".to_string(),
        FnMeta {
            func: math::randomNormal::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "unitConvert".to_string(),
        FnMeta {
            func: math::unitConvert::run,
            min_args: 3,
            max_args: 3,
        },
    );
    registry.insert(
        "currencyFormat".to_string(),
        FnMeta {
            func: math::currencyFormat::run,
            min_args: 1,
            max_args: 3,
        },
    );
    registry.insert(
        "addTime".to_string(),
        FnMeta {
            func: time::addTime::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "subtractTime".to_string(),
        FnMeta {
            func: time::subtractTime::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "ageFrom".to_string(),
        FnMeta {
            func: time::ageFrom::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "calendarWeek".to_string(),
        FnMeta {
            func: time::calendarWeek::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "weekday".to_string(),
        FnMeta {
            func: time::weekday::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "countdownText".to_string(),
        FnMeta {
            func: time::countdownText::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "daysInMonth".to_string(),
        FnMeta {
            func: time::daysInMonth::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "discordTimestamp".to_string(),
        FnMeta {
            func: time::discordTimestamp::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "startOfDay".to_string(),
        FnMeta {
            func: time::startOfDay::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "endOfDay".to_string(),
        FnMeta {
            func: time::endOfDay::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "startOfWeek".to_string(),
        FnMeta {
            func: time::startOfWeek::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "isLeapYear".to_string(),
        FnMeta {
            func: time::isLeapYear::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "isWeekend".to_string(),
        FnMeta {
            func: time::isWeekend::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "parseDate".to_string(),
        FnMeta {
            func: time::parseDate::run,
            min_args: 1,
            max_args: 3,
        },
    );
    registry.insert(
        "parseDuration".to_string(),
        FnMeta {
            func: time::parseDuration::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "timeUntil".to_string(),
        FnMeta {
            func: time::timeUntil::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "timezoneConvert".to_string(),
        FnMeta {
            func: time::timezoneConvert::run,
            min_args: 3,
            max_args: 4,
        },
    );
    registry.insert(
        "timezoneOffset".to_string(),
        FnMeta {
            func: time::timezoneOffset::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "toOrdinal".to_string(),
        FnMeta {
            func: time::toOrdinal::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "coalesce".to_string(),
        FnMeta {
            func: control::coalesce::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "isEmpty".to_string(),
        FnMeta {
            func: control::isEmpty::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "isEmail".to_string(),
        FnMeta {
            func: control::isEmail::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "isSnowflake".to_string(),
        FnMeta {
            func: control::isSnowflake::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "breakLoop".to_string(),
        FnMeta {
            func: loops::breakLoop::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "continueLoop".to_string(),
        FnMeta {
            func: loops::continueLoop::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "arg".to_string(),
        FnMeta {
            func: context::arg::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "argsFrom".to_string(),
        FnMeta {
            func: context::argsFrom::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "lastArg".to_string(),
        FnMeta {
            func: context::lastArg::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "commandPrefix".to_string(),
        FnMeta {
            func: context::commandPrefix::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "httpBasicAuth".to_string(),
        FnMeta {
            func: http::httpBasicAuth::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "httpBearer".to_string(),
        FnMeta {
            func: http::httpBearer::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "httpBody".to_string(),
        FnMeta {
            func: http::httpBody::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "httpGetAllHeaders".to_string(),
        FnMeta {
            func: http::httpGetAllHeaders::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "httpLatency".to_string(),
        FnMeta {
            func: http::httpLatency::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "httpQuery".to_string(),
        FnMeta {
            func: http::httpQuery::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "httpFormField".to_string(),
        FnMeta {
            func: http::httpFormField::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "httpRetry".to_string(),
        FnMeta {
            func: http::httpRetry::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "httpTimeout".to_string(),
        FnMeta {
            func: http::httpTimeout::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "hexToInt".to_string(),
        FnMeta {
            func: utility::hexToInt::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "intToHex".to_string(),
        FnMeta {
            func: utility::intToHex::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "hslToRgb".to_string(),
        FnMeta {
            func: utility::hslToRgb::run,
            min_args: 3,
            max_args: 3,
        },
    );
    registry.insert(
        "rgbToHsl".to_string(),
        FnMeta {
            func: utility::rgbToHsl::run,
            min_args: 3,
            max_args: 3,
        },
    );
    registry.insert(
        "colorBlend".to_string(),
        FnMeta {
            func: utility::colorBlend::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "colorLighten".to_string(),
        FnMeta {
            func: utility::colorLighten::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "colorDarken".to_string(),
        FnMeta {
            func: utility::colorDarken::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "colorContrast".to_string(),
        FnMeta {
            func: utility::colorContrast::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "isLightColor".to_string(),
        FnMeta {
            func: utility::isLightColor::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "colorName".to_string(),
        FnMeta {
            func: utility::colorName::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "crc32".to_string(),
        FnMeta {
            func: utility::crc32::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "sha1".to_string(),
        FnMeta {
            func: utility::sha1::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "sha512".to_string(),
        FnMeta {
            func: utility::sha512::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "nanoid".to_string(),
        FnMeta {
            func: utility::nanoid::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "randomHex".to_string(),
        FnMeta {
            func: utility::randomHex::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "randomPassword".to_string(),
        FnMeta {
            func: utility::randomPassword::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "progressBar".to_string(),
        FnMeta {
            func: utility::progressBar::run,
            min_args: 2,
            max_args: 5,
        },
    );
    registry.insert(
        "parsePermissions".to_string(),
        FnMeta {
            func: utility::parsePermissions::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "findGuild".to_string(),
        FnMeta {
            func: utility::findGuild::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "clearEmbed".to_string(),
        FnMeta {
            func: embeds::clearEmbed::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "embedFieldCount".to_string(),
        FnMeta {
            func: embeds::embedFieldCount::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "embedLength".to_string(),
        FnMeta {
            func: embeds::embedLength::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "removeField".to_string(),
        FnMeta {
            func: embeds::removeField::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "editField".to_string(),
        FnMeta {
            func: embeds::editField::run,
            min_args: 3,
            max_args: 5,
        },
    );
    registry.insert(
        "embedToJson".to_string(),
        FnMeta {
            func: embeds::embedToJson::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "embedFromJson".to_string(),
        FnMeta {
            func: embeds::embedFromJson::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "aiSummarize".to_string(),
        FnMeta {
            func: ai::aiSummarize::run,
            min_args: 2,
            max_args: 4,
        },
    );
    registry.insert(
        "aiTranslate".to_string(),
        FnMeta {
            func: ai::aiTranslate::run,
            min_args: 3,
            max_args: 4,
        },
    );
    registry.insert(
        "aiRewrite".to_string(),
        FnMeta {
            func: ai::aiRewrite::run,
            min_args: 3,
            max_args: 4,
        },
    );
    registry.insert(
        "aiSentiment".to_string(),
        FnMeta {
            func: ai::aiSentiment::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "aiModerate".to_string(),
        FnMeta {
            func: ai::aiModerate::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "incrVar".to_string(),
        FnMeta {
            func: variables::incrVar::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "decrVar".to_string(),
        FnMeta {
            func: variables::decrVar::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "incrUserVar".to_string(),
        FnMeta {
            func: variables::incrUserVar::run,
            min_args: 1,
            max_args: 3,
        },
    );
    registry.insert(
        "decrUserVar".to_string(),
        FnMeta {
            func: variables::decrUserVar::run,
            min_args: 1,
            max_args: 3,
        },
    );
    registry.insert(
        "transferVar".to_string(),
        FnMeta {
            func: variables::transferVar::run,
            min_args: 4,
            max_args: 4,
        },
    );
    registry.insert(
        "copyVar".to_string(),
        FnMeta {
            func: variables::copyVar::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "renameVar".to_string(),
        FnMeta {
            func: variables::renameVar::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "swapVars".to_string(),
        FnMeta {
            func: variables::swapVars::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "userVarList".to_string(),
        FnMeta {
            func: variables::userVarList::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "serverVarList".to_string(),
        FnMeta {
            func: variables::serverVarList::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "userVarCount".to_string(),
        FnMeta {
            func: variables::userVarCount::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "varExpire".to_string(),
        FnMeta {
            func: variables::varExpire::run,
            min_args: 2,
            max_args: 4,
        },
    );
    registry.insert(
        "scheduleCount".to_string(),
        FnMeta {
            func: schedule::scheduleCount::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "scheduleInfo".to_string(),
        FnMeta {
            func: schedule::scheduleInfo::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "scheduleRunNow".to_string(),
        FnMeta {
            func: schedule::scheduleRunNow::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "scheduleReschedule".to_string(),
        FnMeta {
            func: schedule::scheduleReschedule::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "entitlementList".to_string(),
        FnMeta {
            func: monetization::entitlementList::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "skuName".to_string(),
        FnMeta {
            func: monetization::skuName::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "subscriptionStatus".to_string(),
        FnMeta {
            func: monetization::subscriptionStatus::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "createTestEntitlement".to_string(),
        FnMeta {
            func: monetization::createTestEntitlement::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "deleteTestEntitlement".to_string(),
        FnMeta {
            func: monetization::deleteTestEntitlement::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "consumeEntitlement".to_string(),
        FnMeta {
            func: monetization::consumeEntitlement::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "premiumButton".to_string(),
        FnMeta {
            func: monetization::premiumButton::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "userStatus".to_string(),
        FnMeta {
            func: users::userStatus::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "isAdmin".to_string(),
        FnMeta {
            func: users::isAdmin::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "isBooster".to_string(),
        FnMeta {
            func: users::isBooster::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "isBot".to_string(),
        FnMeta {
            func: users::isBot::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "isUserDMEnabled".to_string(),
        FnMeta {
            func: users::isUserDMEnabled::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "userJoined".to_string(),
        FnMeta {
            func: users::userJoined::run,
            min_args: 0,
            max_args: 2,
        },
    );

    // Channels
    registry.insert(
        "channelName".to_string(),
        FnMeta {
            func: channels::channelName::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "channelCount".to_string(),
        FnMeta {
            func: channels::channelCount::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "channelExists".to_string(),
        FnMeta {
            func: channels::channelExists::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "channelPosition".to_string(),
        FnMeta {
            func: channels::channelPosition::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "channelTopic".to_string(),
        FnMeta {
            func: channels::channelTopic::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "channelType".to_string(),
        FnMeta {
            func: channels::channelType::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "channelNames".to_string(),
        FnMeta {
            func: channels::channelNames::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "serverChannels".to_string(),
        FnMeta {
            func: channels::serverChannels::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "categoryID".to_string(),
        FnMeta {
            func: channels::categoryID::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "categoryCount".to_string(),
        FnMeta {
            func: channels::categoryCount::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "categoryChannels".to_string(),
        FnMeta {
            func: channels::categoryChannels::run,
            min_args: 1,
            max_args: 3,
        },
    );
    registry.insert(
        "afkChannelID".to_string(),
        FnMeta {
            func: channels::afkChannelID::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "rulesChannelID".to_string(),
        FnMeta {
            func: channels::rulesChannelID::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "systemChannelID".to_string(),
        FnMeta {
            func: channels::systemChannelID::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "dmChannelID".to_string(),
        FnMeta {
            func: channels::dmChannelID::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "parentID".to_string(),
        FnMeta {
            func: channels::parentID::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "isNSFW".to_string(),
        FnMeta {
            func: channels::isNSFW::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "lastMessageID".to_string(),
        FnMeta {
            func: channels::lastMessageID::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "lastPinTimestamp".to_string(),
        FnMeta {
            func: channels::lastPinTimestamp::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "getSlowmode".to_string(),
        FnMeta {
            func: channels::getSlowmode::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "voiceUserLimit".to_string(),
        FnMeta {
            func: channels::voiceUserLimit::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "createChannel".to_string(),
        FnMeta {
            func: channels::createChannel::run,
            min_args: 1,
            max_args: 3,
        },
    );
    registry.insert(
        "deleteChannels".to_string(),
        FnMeta {
            func: channels::deleteChannels::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "deleteChannelsByName".to_string(),
        FnMeta {
            func: channels::deleteChannelsByName::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "modifyChannel".to_string(),
        FnMeta {
            func: channels::modifyChannel::run,
            min_args: 1,
            max_args: 6,
        },
    );
    registry.insert(
        "editChannelPerms".to_string(),
        FnMeta {
            func: channels::editChannelPerms::run,
            min_args: 3,
            max_args: 100,
        },
    );
    registry.insert(
        "slowMode".to_string(),
        FnMeta {
            func: channels::slowMode::run,
            min_args: 2,
            max_args: 2,
        },
    );

    // Roles
    registry.insert(
        "roleName".to_string(),
        FnMeta {
            func: roles::roleName::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "roleCount".to_string(),
        FnMeta {
            func: roles::roleCount::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "roleExists".to_string(),
        FnMeta {
            func: roles::roleExists::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "rolePosition".to_string(),
        FnMeta {
            func: roles::rolePosition::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "roleNames".to_string(),
        FnMeta {
            func: roles::roleNames::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "serverRoles".to_string(),
        FnMeta {
            func: roles::serverRoles::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "roleColor".to_string(),
        FnMeta {
            func: roles::roleColor::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "rolePerms".to_string(),
        FnMeta {
            func: roles::rolePerms::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "isHoisted".to_string(),
        FnMeta {
            func: roles::isHoisted::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "isMentionable".to_string(),
        FnMeta {
            func: roles::isMentionable::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "hasRole".to_string(),
        FnMeta {
            func: roles::hasRole::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "userRoles".to_string(),
        FnMeta {
            func: roles::userRoles::run,
            min_args: 0,
            max_args: 3,
        },
    );
    registry.insert(
        "highestRole".to_string(),
        FnMeta {
            func: roles::highestRole::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "lowestRole".to_string(),
        FnMeta {
            func: roles::lowestRole::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "highestRoleWithPerms".to_string(),
        FnMeta {
            func: roles::highestRoleWithPerms::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "lowestRoleWithPerms".to_string(),
        FnMeta {
            func: roles::lowestRoleWithPerms::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "roleGrant".to_string(),
        FnMeta {
            func: roles::roleGrant::run,
            min_args: 2,
            max_args: 100,
        },
    );
    registry.insert(
        "createRole".to_string(),
        FnMeta {
            func: roles::createRole::run,
            min_args: 1,
            max_args: 4,
        },
    );
    registry.insert(
        "deleteRole".to_string(),
        FnMeta {
            func: roles::deleteRole::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "modifyRole".to_string(),
        FnMeta {
            func: roles::modifyRole::run,
            min_args: 1,
            max_args: 5,
        },
    );
    registry.insert(
        "modifyRolePerms".to_string(),
        FnMeta {
            func: roles::modifyRolePerms::run,
            min_args: 2,
            max_args: 100,
        },
    );
    registry.insert(
        "colorRole".to_string(),
        FnMeta {
            func: roles::colorRole::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "setUserRoles".to_string(),
        FnMeta {
            func: roles::setUserRoles::run,
            min_args: 2,
            max_args: 100,
        },
    );

    // Bot
    registry.insert(
        "botID".to_string(),
        FnMeta {
            func: bot::botID::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "botOwnerID".to_string(),
        FnMeta {
            func: bot::botOwnerID::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "botTyping".to_string(),
        FnMeta {
            func: bot::botTyping::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "ping".to_string(),
        FnMeta {
            func: bot::ping::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "uptime".to_string(),
        FnMeta {
            func: bot::uptime::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "executionTime".to_string(),
        FnMeta {
            func: bot::executionTime::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "serverCount".to_string(),
        FnMeta {
            func: bot::serverCount::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "allMembersCount".to_string(),
        FnMeta {
            func: bot::allMembersCount::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "serverNames".to_string(),
        FnMeta {
            func: bot::serverNames::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "commandName".to_string(),
        FnMeta {
            func: bot::commandName::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "commandTrigger".to_string(),
        FnMeta {
            func: bot::commandTrigger::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "commandsCount".to_string(),
        FnMeta {
            func: bot::commandsCount::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "botCommands".to_string(),
        FnMeta {
            func: bot::botCommands::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "slashCommandsCount".to_string(),
        FnMeta {
            func: bot::slashCommandsCount::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "slashID".to_string(),
        FnMeta {
            func: bot::slashID::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "enabled".to_string(),
        FnMeta {
            func: bot::enabled::run,
            min_args: 1,
            max_args: 2,
        },
    );

    // Servers
    registry.insert(
        "serverName".to_string(),
        FnMeta {
            func: servers::serverName::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "serverOwner".to_string(),
        FnMeta {
            func: servers::serverOwner::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "serverIcon".to_string(),
        FnMeta {
            func: servers::serverIcon::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "guildBanner".to_string(),
        FnMeta {
            func: servers::serverBanner::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "serverSplash".to_string(),
        FnMeta {
            func: servers::serverSplash::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "serverDiscoverySplash".to_string(),
        FnMeta {
            func: servers::serverDiscoverySplash::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "serverDescription".to_string(),
        FnMeta {
            func: servers::serverDescription::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "serverVerificationLevel".to_string(),
        FnMeta {
            func: servers::serverVerificationLevel::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "membersCount".to_string(),
        FnMeta {
            func: servers::membersCount::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "boostCount".to_string(),
        FnMeta {
            func: servers::boostCount::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "boostLevel".to_string(),
        FnMeta {
            func: servers::boostLevel::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "auditCount".to_string(),
        FnMeta {
            func: audit::auditCount::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "auditEntries".to_string(),
        FnMeta {
            func: audit::auditEntries::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "auditLatest".to_string(),
        FnMeta {
            func: audit::auditLatest::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "auditEntryID".to_string(),
        FnMeta {
            func: audit::auditEntryID::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "auditEntryUser".to_string(),
        FnMeta {
            func: audit::auditEntryUser::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "auditEntryAction".to_string(),
        FnMeta {
            func: audit::auditEntryAction::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "auditEntryTarget".to_string(),
        FnMeta {
            func: audit::auditEntryTarget::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "auditEntryReason".to_string(),
        FnMeta {
            func: audit::auditEntryReason::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "auditEntryChanges".to_string(),
        FnMeta {
            func: audit::auditEntryChanges::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "afkTimeout".to_string(),
        FnMeta {
            func: servers::afkTimeout::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "guildExists".to_string(),
        FnMeta {
            func: servers::guildExists::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "serverEmojis".to_string(),
        FnMeta {
            func: servers::serverEmojis::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "serverInvite".to_string(),
        FnMeta {
            func: invites::serverInvite::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "inviteInfo".to_string(),
        FnMeta {
            func: invites::inviteInfo::run,
            min_args: 2,
            max_args: 2,
        },
    );

    // Moderation
    registry.insert(
        "ban".to_string(),
        FnMeta {
            func: moderation::ban::run,
            min_args: 1,
            max_args: 3,
        },
    );
    registry.insert(
        "kick".to_string(),
        FnMeta {
            func: moderation::kick::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "unban".to_string(),
        FnMeta {
            func: moderation::unban::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "timeout".to_string(),
        FnMeta {
            func: moderation::timeout::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "untimeOut".to_string(),
        FnMeta {
            func: moderation::untimeOut::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "clear".to_string(),
        FnMeta {
            func: moderation::clear::run,
            min_args: 1,
            max_args: 3,
        },
    );
    registry.insert(
        "getBanReason".to_string(),
        FnMeta {
            func: moderation::getBanReason::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "isBanned".to_string(),
        FnMeta {
            func: moderation::isBanned::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "isTimedOut".to_string(),
        FnMeta {
            func: moderation::isTimedOut::run,
            min_args: 0,
            max_args: 1,
        },
    );

    // Advanced Moderation
    registry.insert(
        "spamDetect".to_string(),
        FnMeta {
            func: moderation::spamDetect::run,
            min_args: 1,
            max_args: 3,
        },
    );
    registry.insert(
        "raidDetect".to_string(),
        FnMeta {
            func: moderation::raidDetect::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "duplicateDetect".to_string(),
        FnMeta {
            func: moderation::duplicateDetect::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "mentionSpamDetect".to_string(),
        FnMeta {
            func: moderation::mentionSpamDetect::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "linkSpamDetect".to_string(),
        FnMeta {
            func: moderation::linkSpamDetect::run,
            min_args: 1,
            max_args: 3,
        },
    );
    registry.insert(
        "capsDetect".to_string(),
        FnMeta {
            func: moderation::capsDetect::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "emojiSpamDetect".to_string(),
        FnMeta {
            func: moderation::emojiSpamDetect::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "newAccountDetect".to_string(),
        FnMeta {
            func: moderation::newAccountDetect::run,
            min_args: 1,
            max_args: 2,
        },
    );

    // AI
    registry.insert(
        "ai".to_string(),
        FnMeta {
            func: ai::ai::run,
            min_args: 2,
            max_args: 5,
        },
    );
    registry.insert(
        "aiCtx".to_string(),
        FnMeta {
            func: ai::aiCtx::run,
            min_args: 2,
            max_args: 5,
        },
    );
    registry.insert(
        "aiDecide".to_string(),
        FnMeta {
            func: ai::aiDecide::run,
            min_args: 3,
            max_args: 4,
        },
    );
    registry.insert(
        "aiDecideCtx".to_string(),
        FnMeta {
            func: ai::aiDecideCtx::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "aiExtract".to_string(),
        FnMeta {
            func: ai::aiExtract::run,
            min_args: 3,
            max_args: 4,
        },
    );
    registry.insert(
        "aiExtractCtx".to_string(),
        FnMeta {
            func: ai::aiExtractCtx::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "aiClassify".to_string(),
        FnMeta {
            func: ai::aiClassify::run,
            min_args: 3,
            max_args: 4,
        },
    );
    registry.insert(
        "aiClassifyCtx".to_string(),
        FnMeta {
            func: ai::aiClassifyCtx::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "imageAnalyze".to_string(),
        FnMeta {
            func: ai::imageAnalyze::run,
            min_args: 2,
            max_args: 4,
        },
    );

    // Voice
    registry.insert(
        "isInVoice".to_string(),
        FnMeta {
            func: voice::isInVoice::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "userVoiceChannel".to_string(),
        FnMeta {
            func: voice::userVoiceChannel::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "voiceMembers".to_string(),
        FnMeta {
            func: voice::voiceMembers::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "voiceMemberCount".to_string(),
        FnMeta {
            func: voice::voiceMemberCount::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "voiceOld".to_string(),
        FnMeta {
            func: voice::voiceOld::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "voiceNew".to_string(),
        FnMeta {
            func: voice::voiceNew::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "voiceEmpty".to_string(),
        FnMeta {
            func: voice::voiceEmpty::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "voiceFull".to_string(),
        FnMeta {
            func: voice::voiceFull::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "userSelfMuted".to_string(),
        FnMeta {
            func: voice::userSelfMuted::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "userSelfDeafened".to_string(),
        FnMeta {
            func: voice::userSelfDeafened::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "userStreaming".to_string(),
        FnMeta {
            func: voice::userStreaming::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "userServerMuted".to_string(),
        FnMeta {
            func: voice::userServerMuted::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "userServerDeafened".to_string(),
        FnMeta {
            func: voice::userServerDeafened::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "voiceMove".to_string(),
        FnMeta {
            func: voice::voiceMove::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "voiceKick".to_string(),
        FnMeta {
            func: voice::voiceKick::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "mute".to_string(),
        FnMeta {
            func: moderation::mute::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "unmute".to_string(),
        FnMeta {
            func: moderation::unmute::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "deafen".to_string(),
        FnMeta {
            func: moderation::deafen::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "undeafen".to_string(),
        FnMeta {
            func: moderation::undeafen::run,
            min_args: 1,
            max_args: 1,
        },
    );

    // Message
    registry.insert(
        "dm".to_string(),
        FnMeta {
            func: message::dm::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "deleteMessage".to_string(),
        FnMeta {
            func: message::deleteMessage::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "editMessage".to_string(),
        FnMeta {
            func: message::editMessage::run,
            min_args: 3,
            max_args: 3,
        },
    );
    registry.insert(
        "ephemeral".to_string(),
        FnMeta {
            func: message::ephemeral::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "isMentioned".to_string(),
        FnMeta {
            func: message::isMentioned::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "mentioned".to_string(),
        FnMeta {
            func: message::mentioned::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "messageID".to_string(),
        FnMeta {
            func: message::messageID::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "repliedMessageID".to_string(),
        FnMeta {
            func: message::repliedMessageID::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "pinMessage".to_string(),
        FnMeta {
            func: message::pinMessage::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "unpinMessage".to_string(),
        FnMeta {
            func: message::unpinMessage::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "publishMessage".to_string(),
        FnMeta {
            func: message::publishMessage::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "getAttachments".to_string(),
        FnMeta {
            func: message::getAttachments::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "getMessage".to_string(),
        FnMeta {
            func: message::getMessage::run,
            min_args: 1,
            max_args: 3,
        },
    );
    registry.insert(
        "getEmbedData".to_string(),
        FnMeta {
            func: message::getEmbedData::run,
            min_args: 3,
            max_args: 4,
        },
    );
    registry.insert(
        "isMessageEdited".to_string(),
        FnMeta {
            func: message::isMessageEdited::run,
            min_args: 1,
            max_args: 3,
        },
    );
    registry.insert(
        "useChannel".to_string(),
        FnMeta {
            func: message::useChannel::run,
            min_args: 1,
            max_args: 1,
        },
    );

    // HTTP
    registry.insert(
        "httpGet".to_string(),
        FnMeta {
            func: http::httpGet::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "httpPost".to_string(),
        FnMeta {
            func: http::httpPost::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "httpPut".to_string(),
        FnMeta {
            func: http::httpPut::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "httpDelete".to_string(),
        FnMeta {
            func: http::httpDelete::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "httpPatch".to_string(),
        FnMeta {
            func: http::httpPatch::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "httpAddHeader".to_string(),
        FnMeta {
            func: http::httpAddHeader::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "httpGetHeader".to_string(),
        FnMeta {
            func: http::httpGetHeader::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "httpRemoveHeader".to_string(),
        FnMeta {
            func: http::httpRemoveHeader::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "httpStatus".to_string(),
        FnMeta {
            func: http::httpStatus::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "httpResult".to_string(),
        FnMeta {
            func: http::httpResult::run,
            min_args: 0,
            max_args: 100,
        },
    );

    registry.insert(
        "httpHead".to_string(),
        FnMeta {
            func: http::httpHead::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "httpOptions".to_string(),
        FnMeta {
            func: http::httpOptions::run,
            min_args: 1,
            max_args: 1,
        },
    );

    // JSON
    registry.insert(
        "jsonParse".to_string(),
        FnMeta {
            func: json::jsonParse::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "jsonGet".to_string(),
        FnMeta {
            func: json::jsonGet::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonSet".to_string(),
        FnMeta {
            func: json::jsonSet::run,
            min_args: 2,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonUnset".to_string(),
        FnMeta {
            func: json::jsonUnset::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonExists".to_string(),
        FnMeta {
            func: json::jsonExists::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonClear".to_string(),
        FnMeta {
            func: json::jsonClear::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "jsonStringify".to_string(),
        FnMeta {
            func: json::jsonStringify::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "jsonPretty".to_string(),
        FnMeta {
            func: json::jsonPretty::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "jsonArray".to_string(),
        FnMeta {
            func: json::jsonArray::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonArrayAppend".to_string(),
        FnMeta {
            func: json::jsonArrayAppend::run,
            min_args: 2,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonArrayUnshift".to_string(),
        FnMeta {
            func: json::jsonArrayUnshift::run,
            min_args: 2,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonArrayPop".to_string(),
        FnMeta {
            func: json::jsonArrayPop::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonArrayShift".to_string(),
        FnMeta {
            func: json::jsonArrayShift::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonArrayReverse".to_string(),
        FnMeta {
            func: json::jsonArrayReverse::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonArraySort".to_string(),
        FnMeta {
            func: json::jsonArraySort::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonArrayCount".to_string(),
        FnMeta {
            func: json::jsonArrayCount::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonArrayIndex".to_string(),
        FnMeta {
            func: json::jsonArrayIndex::run,
            min_args: 2,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonJoinArray".to_string(),
        FnMeta {
            func: json::jsonJoinArray::run,
            min_args: 2,
            max_args: 100,
        },
    );
    registry.insert(
        "jsonMerge".to_string(),
        FnMeta {
            func: json::jsonMerge::run,
            min_args: 2,
            max_args: 100,
        },
    );

    // Components
    registry.insert(
        "addButton".to_string(),
        FnMeta {
            func: components::addButton::run,
            min_args: 2,
            max_args: 6,
        },
    );
    registry.insert(
        "newSelectMenu".to_string(),
        FnMeta {
            func: components::newSelectMenu::run,
            min_args: 1,
            max_args: 4,
        },
    );
    registry.insert(
        "addSelectMenuOption".to_string(),
        FnMeta {
            func: components::addSelectMenuOption::run,
            min_args: 2,
            max_args: 5,
        },
    );
    registry.insert(
        "newModal".to_string(),
        FnMeta {
            func: components::newModal::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "addTextInput".to_string(),
        FnMeta {
            func: components::addTextInput::run,
            min_args: 2,
            max_args: 7,
        },
    );
    registry.insert(
        "editButton".to_string(),
        FnMeta {
            func: components::editButton::run,
            min_args: 3,
            max_args: 6,
        },
    );
    registry.insert(
        "editSelectMenu".to_string(),
        FnMeta {
            func: components::editSelectMenu::run,
            min_args: 3,
            max_args: 5,
        },
    );
    registry.insert(
        "editSelectMenuOption".to_string(),
        FnMeta {
            func: components::editSelectMenuOption::run,
            min_args: 3,
            max_args: 7,
        },
    );
    registry.insert(
        "removeAllComponents".to_string(),
        FnMeta {
            func: components::removeAllComponents::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "removeButtons".to_string(),
        FnMeta {
            func: components::removeButtons::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "removeComponent".to_string(),
        FnMeta {
            func: components::removeComponent::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "defer".to_string(),
        FnMeta {
            func: components::defer::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "update".to_string(),
        FnMeta {
            func: components::update::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "inputValue".to_string(),
        FnMeta {
            func: components::inputValue::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "customID".to_string(),
        FnMeta {
            func: components::customID::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "addUserSelect".to_string(),
        FnMeta {
            func: components::addUserSelect::run,
            min_args: 1,
            max_args: 4,
        },
    );
    registry.insert(
        "addRoleSelect".to_string(),
        FnMeta {
            func: components::addRoleSelect::run,
            min_args: 1,
            max_args: 4,
        },
    );
    registry.insert(
        "addMentionableSelect".to_string(),
        FnMeta {
            func: components::addMentionableSelect::run,
            min_args: 1,
            max_args: 4,
        },
    );
    registry.insert(
        "getUserSelectUserID".to_string(),
        FnMeta {
            func: components::getUserSelectUserID::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "getUserSelectUserIDs".to_string(),
        FnMeta {
            func: components::getUserSelectUserIDs::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "getUserSelectUserCount".to_string(),
        FnMeta {
            func: components::getUserSelectUserCount::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "getRoleSelectRoleID".to_string(),
        FnMeta {
            func: components::getRoleSelectRoleID::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "getRoleSelectRoleIDs".to_string(),
        FnMeta {
            func: components::getRoleSelectRoleIDs::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "getRoleSelectRoleCount".to_string(),
        FnMeta {
            func: components::getRoleSelectRoleCount::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "getMentionableSelectUserID".to_string(),
        FnMeta {
            func: components::getMentionableSelectUserID::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "getMentionableSelectUserIDs".to_string(),
        FnMeta {
            func: components::getMentionableSelectUserIDs::run,
            min_args: 0,
            max_args: 2,
        },
    );
    registry.insert(
        "getMentionableSelectUserCount".to_string(),
        FnMeta {
            func: components::getMentionableSelectUserCount::run,
            min_args: 0,
            max_args: 0,
        },
    );

    // Loops
    registry.insert(
        "loopIndex".to_string(),
        FnMeta {
            func: loops::loopIndex::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "loopValue".to_string(),
        FnMeta {
            func: loops::loopValue::run,
            min_args: 0,
            max_args: 0,
        },
    );
    // repeat, forSplit, forJson are intercepted in runtime.rs — no registration needed

    // Events
    registry.insert(
        "createEvent".to_string(),
        FnMeta {
            func: events::createEvent::run,
            min_args: 3,
            max_args: 4,
        },
    );
    registry.insert(
        "editEvent".to_string(),
        FnMeta {
            func: events::editEvent::run,
            min_args: 1,
            max_args: 4,
        },
    );
    registry.insert(
        "deleteEvent".to_string(),
        FnMeta {
            func: events::deleteEvent::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "eventName".to_string(),
        FnMeta {
            func: events::eventName::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "eventDescription".to_string(),
        FnMeta {
            func: events::eventDescription::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "eventStart".to_string(),
        FnMeta {
            func: events::eventStart::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "eventEnd".to_string(),
        FnMeta {
            func: events::eventEnd::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "eventStatus".to_string(),
        FnMeta {
            func: events::eventStatus::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "eventChannel".to_string(),
        FnMeta {
            func: events::eventChannel::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "eventSubscribers".to_string(),
        FnMeta {
            func: events::eventSubscribers::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "eventCount".to_string(),
        FnMeta {
            func: events::eventCount::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "serverEvents".to_string(),
        FnMeta {
            func: events::serverEvents::run,
            min_args: 0,
            max_args: 0,
        },
    );

    // Stickers
    registry.insert(
        "stickerName".to_string(),
        FnMeta {
            func: stickers::stickerName::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "stickerID".to_string(),
        FnMeta {
            func: stickers::stickerID::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "stickerExists".to_string(),
        FnMeta {
            func: stickers::stickerExists::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "stickerDescription".to_string(),
        FnMeta {
            func: stickers::stickerDescription::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "stickerEmoji".to_string(),
        FnMeta {
            func: stickers::stickerEmoji::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "stickerCount".to_string(),
        FnMeta {
            func: stickers::stickerCount::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "serverStickers".to_string(),
        FnMeta {
            func: stickers::serverStickers::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "deleteSticker".to_string(),
        FnMeta {
            func: stickers::deleteSticker::run,
            min_args: 1,
            max_args: 1,
        },
    );

    // Stage
    registry.insert(
        "stageCreate".to_string(),
        FnMeta {
            func: stage::stageCreate::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "stageEdit".to_string(),
        FnMeta {
            func: stage::stageEdit::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "stageDelete".to_string(),
        FnMeta {
            func: stage::stageDelete::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "stageTopic".to_string(),
        FnMeta {
            func: stage::stageTopic::run,
            min_args: 1,
            max_args: 1,
        },
    );

    // Invites
    registry.insert(
        "createInvite".to_string(),
        FnMeta {
            func: invites::createInvite::run,
            min_args: 1,
            max_args: 3,
        },
    );
    registry.insert(
        "deleteInvite".to_string(),
        FnMeta {
            func: invites::deleteInvite::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "channelInvites".to_string(),
        FnMeta {
            func: invites::channelInvites::run,
            min_args: 0,
            max_args: 1,
        },
    );

    // String extras
    registry.insert(
        "startsWith".to_string(),
        FnMeta {
            func: string::startsWith::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "endsWith".to_string(),
        FnMeta {
            func: string::endsWith::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "indexOf".to_string(),
        FnMeta {
            func: string::indexOf::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "substring".to_string(),
        FnMeta {
            func: string::substring::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "regexMatch".to_string(),
        FnMeta {
            func: string::regexMatch::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "regexReplace".to_string(),
        FnMeta {
            func: string::regexReplace::run,
            min_args: 3,
            max_args: 3,
        },
    );
    registry.insert(
        "regexCapture".to_string(),
        FnMeta {
            func: string::regexCapture::run,
            min_args: 3,
            max_args: 3,
        },
    );
    registry.insert(
        "regexGroups".to_string(),
        FnMeta {
            func: string::regexGroups::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "regexAll".to_string(),
        FnMeta {
            func: string::regexAll::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "padLeft".to_string(),
        FnMeta {
            func: string::padLeft::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "padRight".to_string(),
        FnMeta {
            func: string::padRight::run,
            min_args: 2,
            max_args: 3,
        },
    );

    // Math extras
    registry.insert(
        "pow".to_string(),
        FnMeta {
            func: math::pow::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "abs".to_string(),
        FnMeta {
            func: math::abs::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "round".to_string(),
        FnMeta {
            func: math::round::run,
            min_args: 1,
            max_args: 2,
        },
    );

    // Channel extras
    registry.insert(
        "channelCreated".to_string(),
        FnMeta {
            func: channels::channelCreated::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "channelWebhooks".to_string(),
        FnMeta {
            func: channels::channelWebhooks::run,
            min_args: 0,
            max_args: 1,
        },
    );

    // Voice extras
    registry.insert(
        "voiceBitrate".to_string(),
        FnMeta {
            func: voice::voiceBitrate::run,
            min_args: 0,
            max_args: 1,
        },
    );

    // Message extras
    registry.insert(
        "messageLink".to_string(),
        FnMeta {
            func: message::messageLink::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "messageLink".to_string(),
        FnMeta {
            func: message::messageLink::run,
            min_args: 1,
            max_args: 2,
        },
    );

    // Invites
    registry.insert(
        "fetchInvite".to_string(),
        FnMeta {
            func: invites::fetchInvite::run,
            min_args: 1,
            max_args: 1,
        },
    );

    // Users extras
    registry.insert(
        "userLocale".to_string(),
        FnMeta {
            func: users::userLocale::run,
            min_args: 0,
            max_args: 1,
        },
    );

    // Users extras
    registry.insert(
        "isModerator".to_string(),
        FnMeta {
            func: users::isModerator::run,
            min_args: 0,
            max_args: 1,
        },
    );

    // Roles extras
    registry.insert(
        "roleMembers".to_string(),
        FnMeta {
            func: roles::roleMembers::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "roleMemberCount".to_string(),
        FnMeta {
            func: roles::roleMemberCount::run,
            min_args: 0,
            max_args: 1,
        },
    );

    // Time extras
    registry.insert(
        "timeDiff".to_string(),
        FnMeta {
            func: time::timeDiff::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "fromTimestamp".to_string(),
        FnMeta {
            func: time::fromTimestamp::run,
            min_args: 1,
            max_args: 2,
        },
    );

    // Forums
    registry.insert(
        "createPost".to_string(),
        FnMeta {
            func: forums::createPost::run,
            min_args: 2,
            max_args: 4,
        },
    );
    registry.insert(
        "postTags".to_string(),
        FnMeta {
            func: forums::postTags::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "setPostTags".to_string(),
        FnMeta {
            func: forums::setPostTags::run,
            min_args: 1,
            max_args: 100,
        },
    );
    registry.insert(
        "forumTags".to_string(),
        FnMeta {
            func: forums::forumTags::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "forumTagID".to_string(),
        FnMeta {
            func: forums::forumTagID::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "forumTagEmoji".to_string(),
        FnMeta {
            func: forums::forumTagEmoji::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "forumTagModerated".to_string(),
        FnMeta {
            func: forums::forumTagModerated::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "createForumTag".to_string(),
        FnMeta {
            func: forums::createForumTag::run,
            min_args: 2,
            max_args: 4,
        },
    );
    registry.insert(
        "editForumTag".to_string(),
        FnMeta {
            func: forums::editForumTag::run,
            min_args: 2,
            max_args: 4,
        },
    );
    registry.insert(
        "deleteForumTag".to_string(),
        FnMeta {
            func: forums::deleteForumTag::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "forumPosts".to_string(),
        FnMeta {
            func: forums::forumPosts::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "forumPostCount".to_string(),
        FnMeta {
            func: forums::forumPostCount::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "forumPostLock".to_string(),
        FnMeta {
            func: forums::forumPostLock::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "forumPostPin".to_string(),
        FnMeta {
            func: forums::forumPostPin::run,
            min_args: 1,
            max_args: 1,
        },
    );

    // Polls
    registry.insert(
        "pollAddAnswer".to_string(),
        FnMeta {
            func: polls::pollAddAnswer::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "pollAllowMultiselect".to_string(),
        FnMeta {
            func: polls::pollAllowMultiselect::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "pollAnswerVoters".to_string(),
        FnMeta {
            func: polls::pollAnswerVoters::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "pollAnswerVotes".to_string(),
        FnMeta {
            func: polls::pollAnswerVotes::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "pollCreate".to_string(),
        FnMeta {
            func: polls::pollCreate::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "pollEnd".to_string(),
        FnMeta {
            func: polls::pollEnd::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "pollGet".to_string(),
        FnMeta {
            func: polls::pollGet::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "pollSend".to_string(),
        FnMeta {
            func: polls::pollSend::run,
            min_args: 0,
            max_args: 2,
        },
    );

    // Soundboard
    registry.insert(
        "soundboardSounds".to_string(),
        FnMeta {
            func: soundboard::soundboardSounds::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "soundboardSound".to_string(),
        FnMeta {
            func: soundboard::soundboardSound::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "soundboardCreate".to_string(),
        FnMeta {
            func: soundboard::soundboardCreate::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "soundboardEdit".to_string(),
        FnMeta {
            func: soundboard::soundboardEdit::run,
            min_args: 1,
            max_args: 4,
        },
    );
    registry.insert(
        "soundboardDelete".to_string(),
        FnMeta {
            func: soundboard::soundboardDelete::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "soundboardPlay".to_string(),
        FnMeta {
            func: soundboard::soundboardPlay::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "soundboardDefaultSounds".to_string(),
        FnMeta {
            func: soundboard::soundboardDefaultSounds::run,
            min_args: 0,
            max_args: 0,
        },
    );

    // automod
    registry.insert(
        "automodRules".to_string(),
        FnMeta {
            func: automod::automodRules::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "automodRule".to_string(),
        FnMeta {
            func: automod::automodRule::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "automodRuleCreate".to_string(),
        FnMeta {
            func: automod::automodRuleCreate::run,
            min_args: 5,
            max_args: 8,
        },
    );
    registry.insert(
        "automodRuleEdit".to_string(),
        FnMeta {
            func: automod::automodRuleEdit::run,
            min_args: 2,
            max_args: 9,
        },
    );
    registry.insert(
        "automodRuleUpdate".to_string(),
        FnMeta {
            func: automod::automodRuleEdit::run,
            min_args: 2,
            max_args: 9,
        },
    );
    registry.insert(
        "automodRuleDelete".to_string(),
        FnMeta {
            func: automod::automodRuleDelete::run,
            min_args: 2,
            max_args: 2,
        },
    );

    // app emojis
    registry.insert(
        "appEmojis".to_string(),
        FnMeta {
            func: emojis::appEmojis::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "appEmojiCreate".to_string(),
        FnMeta {
            func: emojis::appEmojiCreate::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "appEmojiDelete".to_string(),
        FnMeta {
            func: emojis::appEmojiDelete::run,
            min_args: 1,
            max_args: 1,
        },
    );

    // base64
    registry.insert(
        "base64Encode".to_string(),
        FnMeta {
            func: utility::base64Encode::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "base64Decode".to_string(),
        FnMeta {
            func: utility::base64Decode::run,
            min_args: 1,
            max_args: 1,
        },
    );

    // duration
    registry.insert(
        "duration".to_string(),
        FnMeta {
            func: utility::duration::run,
            min_args: 1,
            max_args: 1,
        },
    );

    // editWelcomeScreen
    registry.insert(
        "editWelcomeScreen".to_string(),
        FnMeta {
            func: servers::editWelcomeScreen::run,
            min_args: 2,
            max_args: 4,
        },
    );

    // entitlements
    registry.insert(
        "entitlements".to_string(),
        FnMeta {
            func: utility::entitlements::run,
            min_args: 0,
            max_args: 0,
        },
    );

    // md5
    registry.insert(
        "md5".to_string(),
        FnMeta {
            func: utility::md5::run,
            min_args: 1,
            max_args: 1,
        },
    );

    // pinList
    registry.insert(
        "pinList".to_string(),
        FnMeta {
            func: message::pinList::run,
            min_args: 0,
            max_args: 1,
        },
    );

    // serverLockdown
    registry.insert(
        "serverLockdown".to_string(),
        FnMeta {
            func: servers::serverLockdown::run,
            min_args: 1,
            max_args: 2,
        },
    );

    // serverModify
    registry.insert(
        "serverModify".to_string(),
        FnMeta {
            func: servers::serverModify::run,
            min_args: 0,
            max_args: 10,
        },
    );

    // sha256
    registry.insert(
        "sha256".to_string(),
        FnMeta {
            func: utility::sha256::run,
            min_args: 1,
            max_args: 1,
        },
    );

    // skus
    registry.insert(
        "skus".to_string(),
        FnMeta {
            func: utility::skus::run,
            min_args: 0,
            max_args: 0,
        },
    );

    // stickerCreate
    registry.insert(
        "stickerCreate".to_string(),
        FnMeta {
            func: stickers::stickerCreate::run,
            min_args: 3,
            max_args: 4,
        },
    );

    // stickerEdit
    registry.insert(
        "stickerEdit".to_string(),
        FnMeta {
            func: stickers::stickerEdit::run,
            min_args: 1,
            max_args: 4,
        },
    );

    // syncPerms
    registry.insert(
        "syncPerms".to_string(),
        FnMeta {
            func: channels::syncPerms::run,
            min_args: 1,
            max_args: 1,
        },
    );

    // threadList
    registry.insert(
        "threadList".to_string(),
        FnMeta {
            func: threads::threadList::run,
            min_args: 1,
            max_args: 3,
        },
    );

    // threadMetadata
    registry.insert(
        "threadMetadata".to_string(),
        FnMeta {
            func: threads::threadMetadata::run,
            min_args: 1,
            max_args: 1,
        },
    );

    // voice functions
    registry.insert(
        "voiceRequestToSpeak".to_string(),
        FnMeta {
            func: voice::voiceRequestToSpeak::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "voiceStatus".to_string(),
        FnMeta {
            func: voice::voiceStatus::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "voiceSuppress".to_string(),
        FnMeta {
            func: voice::voiceSuppress::run,
            min_args: 2,
            max_args: 2,
        },
    );

    // welcomeScreen
    registry.insert(
        "welcomeScreen".to_string(),
        FnMeta {
            func: servers::welcomeScreen::run,
            min_args: 0,
            max_args: 1,
        },
    );

    // New Functions
    registry.insert(
        "memberPending".to_string(),
        FnMeta {
            func: servers::memberPending::run,
            min_args: 0,
            max_args: 1,
        },
    );
    registry.insert(
        "memberSearch".to_string(),
        FnMeta {
            func: servers::memberSearch::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "memberFlags".to_string(),
        FnMeta {
            func: servers::memberFlags::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "createInviteWithRoles".to_string(),
        FnMeta {
            func: invites::createInviteWithRoles::run,
            min_args: 2,
            max_args: 3,
        },
    );
    registry.insert(
        "serverTemplates".to_string(),
        FnMeta {
            func: templates::serverTemplates::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "createServerTemplate".to_string(),
        FnMeta {
            func: templates::createServerTemplate::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "syncServerTemplate".to_string(),
        FnMeta {
            func: templates::syncServerTemplate::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "deleteServerTemplate".to_string(),
        FnMeta {
            func: templates::deleteServerTemplate::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "templateName".to_string(),
        FnMeta {
            func: templates::templateName::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "onboardingEnabled".to_string(),
        FnMeta {
            func: onboarding::onboardingEnabled::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "onboardingMode".to_string(),
        FnMeta {
            func: onboarding::onboardingMode::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "onboardingDefaultChannels".to_string(),
        FnMeta {
            func: onboarding::onboardingDefaultChannels::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "onboardingPrompts".to_string(),
        FnMeta {
            func: onboarding::onboardingPrompts::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "messageFlags".to_string(),
        FnMeta {
            func: message::messageFlags::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "forwardMessage".to_string(),
        FnMeta {
            func: message::forwardMessage::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "messageSnapshot".to_string(),
        FnMeta {
            func: message::messageSnapshot::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "suppressEmbeds".to_string(),
        FnMeta {
            func: message::suppressEmbeds::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "effectivePerms".to_string(),
        FnMeta {
            func: permissions::effectivePerms::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "hasPerm".to_string(),
        FnMeta {
            func: permissions::hasPerm::run,
            min_args: 3,
            max_args: 3,
        },
    );
    registry.insert(
        "permNames".to_string(),
        FnMeta {
            func: permissions::permNames::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "channelOverwrites".to_string(),
        FnMeta {
            func: permissions::channelOverwrites::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "voiceRegion".to_string(),
        FnMeta {
            func: voice::voiceRegion::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "voiceQuality".to_string(),
        FnMeta {
            func: voice::voiceQuality::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "stageSpeakers".to_string(),
        FnMeta {
            func: stage::stageSpeakers::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "stageAudience".to_string(),
        FnMeta {
            func: stage::stageAudience::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "editWebhookMessage".to_string(),
        FnMeta {
            func: webhooks::editWebhookMessage::run,
            min_args: 4,
            max_args: 4,
        },
    );
    registry.insert(
        "deleteWebhookMessage".to_string(),
        FnMeta {
            func: webhooks::deleteWebhookMessage::run,
            min_args: 3,
            max_args: 3,
        },
    );
    registry.insert(
        "getWebhookMessage".to_string(),
        FnMeta {
            func: webhooks::getWebhookMessage::run,
            min_args: 3,
            max_args: 3,
        },
    );
    registry.insert(
        "sendWebhook".to_string(),
        FnMeta {
            func: webhooks::sendWebhook::run,
            min_args: 1,
            max_args: 3,
        },
    );
    registry.insert(
        "webhookCreate".to_string(),
        FnMeta {
            func: webhooks::webhookCreate::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "webhookDelete".to_string(),
        FnMeta {
            func: webhooks::webhookDelete::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "snowflakeTimestamp".to_string(),
        FnMeta {
            func: utility::snowflakeTimestamp::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "snowflakeAge".to_string(),
        FnMeta {
            func: utility::snowflakeAge::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "bulkBan".to_string(),
        FnMeta {
            func: utility::bulkBan::run,
            min_args: 1,
            max_args: 3,
        },
    );
    registry.insert(
        "uuid".to_string(),
        FnMeta {
            func: utility::uuid::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "hexToRgb".to_string(),
        FnMeta {
            func: utility::hexToRgb::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "rgbToHex".to_string(),
        FnMeta {
            func: utility::rgbToHex::run,
            min_args: 3,
            max_args: 3,
        },
    );
    registry.insert(
        "hslToHex".to_string(),
        FnMeta {
            func: utility::hslToHex::run,
            min_args: 3,
            max_args: 3,
        },
    );
    registry.insert(
        "hexToHsl".to_string(),
        FnMeta {
            func: utility::hexToHsl::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "colorInvert".to_string(),
        FnMeta {
            func: utility::colorInvert::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "formatBytes".to_string(),
        FnMeta {
            func: utility::formatBytes::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "charCode".to_string(),
        FnMeta {
            func: utility::charCode::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "fromCharCode".to_string(),
        FnMeta {
            func: utility::fromCharCode::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "entropy".to_string(),
        FnMeta {
            func: utility::entropy::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "validate".to_string(),
        FnMeta {
            func: utility::validate::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "currentShard".to_string(),
        FnMeta {
            func: bot::currentShard::run,
            min_args: 0,
            max_args: 0,
        },
    );
    registry.insert(
        "totalShards".to_string(),
        FnMeta {
            func: bot::totalShards::run,
            min_args: 0,
            max_args: 0,
        },
    );
    // New functions
    registry.insert(
        "eventInvite".to_string(),
        FnMeta {
            func: events::eventInvite::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "eventUpdateStatus".to_string(),
        FnMeta {
            func: events::eventUpdateStatus::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "eventCover".to_string(),
        FnMeta {
            func: events::eventCover::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "pollAnswerDetails".to_string(),
        FnMeta {
            func: polls::pollAnswerDetails::run,
            min_args: 2,
            max_args: 2,
        },
    );
    registry.insert(
        "pollExpiration".to_string(),
        FnMeta {
            func: polls::pollExpiration::run,
            min_args: 1,
            max_args: 2,
        },
    );
    registry.insert(
        "onboardingSetMode".to_string(),
        FnMeta {
            func: onboarding::onboardingSetMode::run,
            min_args: 1,
            max_args: 1,
        },
    );
    registry.insert(
        "onboardingSetEnabled".to_string(),
        FnMeta {
            func: onboarding::onboardingSetEnabled::run,
            min_args: 1,
            max_args: 1,
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::DiscordContext;
    use std::collections::BTreeSet;

    #[test]
    fn docs_match_the_registry() {
        let mut registry = HashMap::new();
        register(&mut registry);
        let registered: BTreeSet<String> = registry.keys().map(|k| format!("Z{}", k)).collect();

        let docs: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../../docs/functions.json")).unwrap();
        let documented: BTreeSet<String> = docs
            .iter()
            .map(|d| d["name"].as_str().unwrap().to_string())
            .collect();

        let handled_by_runtime: BTreeSet<String> = [
            "Zasync",
            "Zawait",
            "Zdelay",
            "ZforJson",
            "ZforSplit",
            "ZforRange",
            "Zrepeat",
            "Zswitch",
            "ZwhileLoop",
        ]
        .iter()
        .map(|n| n.to_string())
        .collect();
        let undocumented: Vec<_> = registered.difference(&documented).collect();
        let unregistered: Vec<_> = documented
            .difference(&registered)
            .filter(|n| !handled_by_runtime.contains(*n))
            .collect();
        assert!(
            undocumented.is_empty() && unregistered.is_empty(),
            "undocumented: {:?}, not registered: {:?}",
            undocumented,
            unregistered
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn no_function_panics_on_bad_input() {
        let mut registry = HashMap::new();
        register(&mut registry);

        let mut context = DiscordContext::default();
        context.author_id = "1".to_string();
        context.channel_id = "2".to_string();
        context.guild_id = "3".to_string();
        context.message = "hello".to_string();
        context.bot_id = "4".to_string();

        let big = "9".repeat(40);
        let values: Vec<&str> = vec![
            "",
            " ",
            "0",
            "-1",
            "1",
            "5",
            "abc",
            "1.5",
            "NaN",
            "inf",
            "-0",
            "9223372036854775807",
            "-9223372036854775808",
            "18446744073709551615",
            &big,
            "é😀",
            "%Y-%m-%d",
            "%Q",
            "%",
            "{}",
            "[]",
            "[1,2",
            "null",
            "#ff00zz",
            "1d",
            "99999999999y",
            "a;b",
            "\\",
            "true",
            "../../x",
        ];

        let previous_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));

        let mut names: Vec<&String> = registry.keys().collect();
        names.sort();
        let mut failures: Vec<String> = Vec::new();
        for name in names {
            let meta = &registry[name];
            for count in meta.min_args..=meta.max_args.min(6) {
                for value in &values {
                    for first in [value, &"1"] {
                        let mut args = vec![value.to_string(); count];
                        if let Some(slot) = args.get_mut(0) {
                            *slot = first.to_string();
                        }
                        let func = meta.func;
                        let ctx = &context;
                        let outcome =
                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                func(args.clone(), ctx)
                            }));
                        if outcome.is_err() {
                            failures.push(format!("{} {:?}", name, args));
                            break;
                        }
                    }
                }
            }
        }

        std::panic::set_hook(previous_hook);
        failures.sort();
        failures.dedup_by(|a, b| a.split(' ').next() == b.split(' ').next());
        assert!(
            failures.is_empty(),
            "{} functions panic, first inputs: {:#?}",
            failures.len(),
            failures
        );
    }

    #[test]
    fn trigger_docs_are_in_the_tag_list() {
        let triggers: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../../docs/triggers.json")).unwrap();
        let tags: Vec<String> =
            serde_json::from_str(include_str!("../../docs/triggers_tag.json")).unwrap();
        let mut names: Vec<String> = triggers
            .iter()
            .map(|t| t["name"].as_str().unwrap().to_string())
            .collect();
        names.sort();
        let mut sorted_tags = tags.clone();
        sorted_tags.sort();
        assert_eq!(names, sorted_tags);
    }
}
