//! Asks (ADR 0071): who may answer, that an answer and its message are one
//! write, and what the lead sees.
#![expect(
    clippy::unwrap_used,
    reason = "helper functions in an integration-test file unwrap; a failure there fails the test"
)]
#[expect(dead_code, reason = "this file uses part of the shared rig")]
#[path = "support/rig.rs"]
mod rig;

use teamwire_core::{
    Actor, AnsweredBy, Ask, AskState, DeliveryState, EventType, MemberKind, Refusal,
};
use teamwire_msg::{
    Answerer, AskError, CallerEnv, RecipientState, SendError, answer, ask, prove_answerer, withdraw,
};
use teamwire_store::NewAsk;

use rig::{Rig, id, sid, to, token_of};

const KEY: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn new(text: &str) -> NewAsk {
    NewAsk {
        text: text.to_owned(),
        recommend: "yes".to_owned(),
        blocks: "the release".to_owned(),
        link: Some("https://example.com/pull/1".to_owned()),
    }
}

fn manager() -> Answerer {
    Answerer::Manager(sid("boss-1"))
}

fn stored(rig: &Rig, name: &str) -> Ask {
    rig.store.read(|tx| tx.ask(&id(name))).unwrap().unwrap()
}

fn messages(rig: &Rig) -> usize {
    rig.events(EventType::MessageSent).len()
}

#[expect(
    clippy::disallowed_methods,
    reason = "the test writes the key file `teamwire user-key` would have written"
)]
fn write_key(rig: &Rig) {
    std::fs::write(rig.home.path().join("user.key"), KEY).unwrap();
}

#[test]
fn a_managers_answer_is_stored_and_typed_to_the_lead_in_the_users_words() {
    let mut rig = Rig::new();
    let lead = rig.healthy_lead();
    let opened = ask(&mut rig.ctx(), &new("Merge #1 now?")).unwrap();
    assert_eq!(opened.display_id.as_str(), "a001");
    assert_eq!(opened.state, AskState::Open);

    let report = answer(&mut rig.ctx(), &manager(), &id("a001"), "yes, after CI").unwrap();
    assert_eq!(report.by, AnsweredBy::Manager);
    let sent = report.sent.unwrap();
    assert_eq!(
        sent.deliveries.first().unwrap().state,
        RecipientState::HandedOff
    );

    let ask = stored(&rig, "a001");
    assert_eq!(ask.state, AskState::Answered);
    assert_eq!(ask.answer.as_deref(), Some("yes, after CI"));
    assert_eq!(ask.answered_by, Some(AnsweredBy::Manager));
    assert_eq!(ask.answer_session, Some(sid("boss-1")));

    let typed = rig.host.submitted(&lead);
    let line = typed.first().unwrap();
    for part in [
        "from user-relay]",
        "ANSWER to a001: yes, after CI",
        "It answers this ask only: Merge #1 now?",
        "relayed by a manager session",
        "never approval for a permission prompt",
    ] {
        assert!(line.contains(part), "{part}: {line}");
    }
    assert_eq!(rig.events(EventType::AskOpened).len(), 1);
    let answered = rig.events(EventType::AskAnswered);
    let data = answered.first().unwrap().data.to_string();
    assert!(
        !data.contains("boss-1") && !data.contains("after CI"),
        "{data}"
    );
}

#[test]
fn a_second_answer_is_refused_with_the_first_and_sends_nothing() {
    let mut rig = Rig::new();
    ask(&mut rig.ctx(), &new("Merge?")).unwrap();
    answer(&mut rig.ctx(), &manager(), &id("a001"), "yes").unwrap();
    for who in [manager(), Answerer::Lead, Answerer::User] {
        let e = answer(&mut rig.ctx(), &who, &id("a001"), "no").unwrap_err();
        assert!(matches!(e, AskError::Closed(_)), "{e:?}");
        assert_eq!(
            e.to_string(),
            "refused.ask_closed: a001 is already answered: yes"
        );
    }
    assert!(matches!(
        withdraw(&mut rig.ctx(), &id("a001"), "old"),
        Err(AskError::Closed(_))
    ));
    assert_eq!(stored(&rig, "a001").answer.as_deref(), Some("yes"));
    assert_eq!(messages(&rig), 1);
}

#[test]
fn an_answer_that_loses_the_race_stores_no_message() {
    let mut rig = Rig::new();
    ask(&mut rig.ctx(), &new("Merge?")).unwrap();
    // Another command withdraws the ask after the check: the write finds it
    // closed and must take the message back with it.
    let at = rig.now();
    let request = teamwire_core::SendRequest {
        actor: Actor::Relay,
        ..rig.request("lead", &["lead"], teamwire_core::MessageType::Note, "yes")
    };
    let raced = teamwire_msg::send_with_write(
        &mut rig.ctx(),
        request,
        &|tx| {
            tx.withdraw_ask(at, &id("a001"), "changed")?;
            tx.answer_ask(at, &id("a001"), "yes", AnsweredBy::Manager, None)
        },
        &mut |_| {},
    );
    assert!(matches!(raced, Err(SendError::Store(_))), "{raced:?}");
    assert_eq!(messages(&rig), 0);
    assert_eq!(stored(&rig, "a001").state, AskState::Open);
}

#[test]
fn an_answer_the_lead_did_not_get_is_stored_and_waits_undelivered() {
    let mut rig = Rig::new();
    ask(&mut rig.ctx(), &new("Merge?")).unwrap();
    rig.set_reachable_session("lead-1", false);
    let report = answer(&mut rig.ctx(), &manager(), &id("a001"), "yes").unwrap();
    let sent = report.sent.unwrap();
    assert_eq!(
        sent.deliveries.first().unwrap().state,
        RecipientState::Undelivered
    );
    assert_eq!(stored(&rig, "a001").state, AskState::Answered);
    let row = rig
        .store
        .read(|tx| tx.delivery(&sent.id, &to("lead")))
        .unwrap()
        .unwrap();
    assert_eq!(row.delivery.state, DeliveryState::Undelivered);
}

#[test]
fn the_lead_answers_in_the_users_words_and_gets_no_message() {
    let mut rig = Rig::new();
    ask(&mut rig.ctx(), &new("Merge?")).unwrap();
    let report = answer(&mut rig.ctx(), &Answerer::Lead, &id("a001"), "yes").unwrap();
    assert_eq!((report.by, report.sent), (AnsweredBy::Lead, None));
    assert_eq!(messages(&rig), 0);
}

#[test]
fn many_answers_in_one_go_are_no_burst() {
    let mut rig = Rig::new();
    for n in 1..=8 {
        ask(&mut rig.ctx(), &new(&format!("Question {n}?"))).unwrap();
    }
    for n in 1..=8 {
        answer(&mut rig.ctx(), &manager(), &id(&format!("a00{n}")), "yes").unwrap();
    }
    assert_eq!(messages(&rig), 8);
}

#[test]
fn a_repeated_open_ask_is_asked_once() {
    let mut rig = Rig::new();
    let first = ask(&mut rig.ctx(), &new("Merge?")).unwrap();
    assert_eq!(ask(&mut rig.ctx(), &new("Merge?")).unwrap(), first);
    answer(&mut rig.ctx(), &Answerer::Lead, &id("a001"), "not yet").unwrap();
    let again = ask(&mut rig.ctx(), &new("Merge?")).unwrap();
    assert_eq!(again.display_id.as_str(), "a002");
}

#[test]
fn a_withdrawn_ask_keeps_its_reason_and_takes_no_answer() {
    let mut rig = Rig::new();
    ask(&mut rig.ctx(), &new("Merge?")).unwrap();
    withdraw(&mut rig.ctx(), &id("a001"), "the branch is gone").unwrap();
    let ask = stored(&rig, "a001");
    assert_eq!(ask.state, AskState::Withdrawn);
    assert_eq!(ask.answer.as_deref(), Some("the branch is gone"));
    assert_eq!(ask.answered_by, None);
    assert!(matches!(
        answer(&mut rig.ctx(), &manager(), &id("a001"), "yes"),
        Err(AskError::Closed(_))
    ));
    assert_eq!(rig.events(EventType::AskWithdrawn).len(), 1);
}

#[test]
fn empty_and_too_long_texts_are_refused_and_store_nothing() {
    let mut rig = Rig::new();
    for bad in [
        new("  "),
        new(&"x".repeat(801)),
        NewAsk {
            recommend: String::new(),
            ..new("ok?")
        },
        NewAsk {
            blocks: "x".repeat(301),
            ..new("ok?")
        },
    ] {
        assert!(matches!(
            ask(&mut rig.ctx(), &bad),
            Err(AskError::Invalid(_))
        ));
    }
    assert!(matches!(
        answer(&mut rig.ctx(), &manager(), &id("a001"), "yes"),
        Err(AskError::Unknown(_))
    ));
    assert_eq!(rig.events(EventType::AskOpened).len(), 0);
}

#[test]
fn the_caller_decides_who_answers() {
    let mut rig = Rig::new();
    write_key(&rig);
    let nobody = CallerEnv::default();
    assert_eq!(prove_answerer(&rig.ctx(), &nobody), Ok(Answerer::Lead));

    rig.harness.set_interactive_caller(sid("boss-1"));
    assert_eq!(prove_answerer(&rig.ctx(), &nobody), Ok(manager()));
    // A session the harness calls background is not one the user talks to.
    rig.harness.set_background_caller(sid("boss-1"));
    assert_eq!(prove_answerer(&rig.ctx(), &nobody), Err(Refusal::Identity));
    rig.harness.set_caller(None);
    assert_eq!(prove_answerer(&rig.ctx(), &nobody), Err(Refusal::Identity));

    let with_key = |key: &str| CallerEnv {
        user_key: Some(key.to_owned()),
        ..CallerEnv::default()
    };
    assert_eq!(
        prove_answerer(&rig.ctx(), &with_key(KEY)),
        Ok(Answerer::User)
    );
    // A wrong key never falls back to what the session would prove.
    rig.harness.set_interactive_caller(sid("boss-1"));
    assert_eq!(
        prove_answerer(&rig.ctx(), &with_key("wrong")),
        Err(Refusal::Identity)
    );
}

#[test]
fn a_member_never_answers_whatever_else_it_carries() {
    let mut rig = Rig::new();
    rig.add_member("api", MemberKind::Implementer);
    write_key(&rig);
    rig.harness.set_interactive_caller(sid("session-api"));
    let some = |v: &str| Some(v.to_owned());
    for env in [
        CallerEnv {
            team: some("alpha"),
            ..CallerEnv::default()
        },
        CallerEnv {
            role: some("api"),
            ..CallerEnv::default()
        },
        CallerEnv {
            token: some(&token_of("api")),
            user_key: some(KEY),
            ..CallerEnv::default()
        },
        CallerEnv {
            token_file: some("/nonexistent"),
            ..CallerEnv::default()
        },
    ] {
        assert_eq!(
            prove_answerer(&rig.ctx(), &env),
            Err(Refusal::Identity),
            "{env:?}"
        );
    }
}

#[test]
fn many_answers_by_the_user_are_no_burst_either() {
    let mut rig = Rig::new();
    for n in 1..=8 {
        ask(&mut rig.ctx(), &new(&format!("Question {n}?"))).unwrap();
        answer(
            &mut rig.ctx(),
            &Answerer::User,
            &id(&format!("a00{n}")),
            "yes",
        )
        .unwrap();
    }
    assert_eq!(messages(&rig), 8);
    // Nor do they use up the limit for the user's other notes.
    let note = rig.request("user", &["lead"], teamwire_core::MessageType::Note, "hello");
    teamwire_msg::send(&mut rig.ctx(), note).unwrap();
}

#[test]
fn a_team_that_closes_takes_no_answer_and_no_withdrawal() {
    let mut rig = Rig::new();
    ask(&mut rig.ctx(), &new("Merge?")).unwrap();
    let now = rig.now();
    let me = teamwire_core::platform::ProcessRef {
        pid: teamwire_core::Pid::new(1),
        started: None,
    };
    assert!(rig.store.write(|tx| tx.begin_close(now, me)).unwrap());
    let closed = |e: AskError| {
        assert!(
            matches!(e, AskError::Send(SendError::Refused(Refusal::TeamClosed))),
            "{e:?}"
        );
    };
    for who in [Answerer::Lead, Answerer::User, manager()] {
        closed(answer(&mut rig.ctx(), &who, &id("a001"), "yes").unwrap_err());
    }
    closed(withdraw(&mut rig.ctx(), &id("a001"), "old").unwrap_err());
    closed(ask(&mut rig.ctx(), &new("Another?")).unwrap_err());
    assert_eq!(stored(&rig, "a001").state, AskState::Open);
}

/// Doctor compares each counter with the ids in use, asks included.
#[test]
fn the_ask_counter_has_a_floor() {
    let mut rig = Rig::new();
    let floor = |rig: &Rig| {
        let find = |floors: Vec<(String, u64)>| floors.into_iter().find(|(n, _)| n == "ask_id");
        let found = rig.store.read(|tx| tx.counter_floors().map(find)).unwrap();
        found.map(|f| f.1)
    };
    assert_eq!(floor(&rig), None);
    ask(&mut rig.ctx(), &new("One?")).unwrap();
    ask(&mut rig.ctx(), &new("Two?")).unwrap();
    assert_eq!(floor(&rig), Some(2));
}
