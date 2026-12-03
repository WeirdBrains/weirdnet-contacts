//! Two real nodes over TCP on 127.0.0.1, each with its own contacts, talking through the service.
use std::sync::Arc;
use weirdnet_contacts::presence::{InSession, Presence, SessionHint};
use weirdnet_contacts::service::serve;
use weirdnet_contacts::{Body, ContactState, Contacts, Delivery, PresenceInfo, UserId, client};
use weirdnet_net::{DiscoveryMode, Handler, Keypair, Multiaddr, Node, NodeConfig, PeerId, WEIRDNET};
use weirdnet_service::net::NetDialer;
use weirdnet_service::{Client, ServiceError};

struct H;
impl Handler<String, String> for H {
    fn request(&self, _: &PeerId, q: String) -> String {
        q
    }
}
type N = Arc<Node<String, String>>;

struct Side {
    node: N,
    contacts: Arc<Contacts>,
    _server: weirdnet_service::net::Server,
}

fn side() -> Side {
    let kp = Keypair::generate_ed25519();
    let cfg = NodeConfig { listen: vec!["/ip4/127.0.0.1/tcp/0".parse().unwrap()], discovery: DiscoveryMode::Disabled, ..Default::default() };
    let node: N = Arc::new(Node::start(&WEIRDNET, kp.clone(), cfg, Arc::new(H)).unwrap());
    let contacts = Arc::new(Contacts::new(kp));
    let server = serve(&node, contacts.clone()).unwrap();
    Side { node, contacts, _server: server }
}

fn addr(n: &N) -> Multiaddr {
    n.reachable_addrs().iter().find(|a| a.contains("/127.0.0.1/") && !a.contains("p2p-circuit")).expect("a loopback address").parse().unwrap()
}

/// A client for `from` that can dial `to`.
fn client_to(from: &Side, to: &Side) -> Client {
    let d = NetDialer::new(from.node.clone());
    d.hint(to.node.peer_id(), vec![addr(&to.node)]);
    Client::new(Arc::new(d))
}

fn code(e: &ServiceError) -> String {
    match e {
        ServiceError::App { code, .. } => code.clone(),
        ServiceError::Refused { reason } => reason.clone(),
        other => other.to_string(),
    }
}

fn text(s: &str) -> Body {
    Body::Text(s.into())
}

#[tokio::test(flavor = "multi_thread")]
async fn contacts_message_see_presence_and_block_over_the_network() {
    let (a, b, c) = (side(), side(), side());
    let (ua, ub): (UserId, UserId) = (a.contacts.id().clone(), b.contacts.id().clone());
    let now = weirdnet_contacts::contacts::now_ms();

    // a writes to b, who does not know a: a message request
    a.contacts.compose(&ub, text("hi, it is Ana"), now).unwrap();
    let a_to_b = client::open_session(&client_to(&a, &b), &ub).await.unwrap();
    assert_eq!(client::flush(&a.contacts, &a_to_b, &ub).await.unwrap(), 1);
    assert_eq!(b.contacts.requests(), std::slice::from_ref(&ua));
    let sent = a.contacts.conversation(&ub).unwrap();
    assert_eq!(sent.entries()[0].delivery, Delivery::Delivered);

    // b trusts a; b shows a status line and a project; the stranger c sees only the base state
    b.contacts.trust(&ua, "Ana", now + 1);
    a.contacts.trust(&ub, "Ben", now + 1);
    b.contacts.set_presence(PresenceInfo {
        state: Presence::Busy,
        status: Some("mixing".into()),
        in_session: SessionHint::Named("Private EP".into()),
        updated_ms: now,
    });
    let seen_by_a = client::presence(&a_to_b).await.unwrap().unwrap();
    assert_eq!(seen_by_a.state, Presence::Busy);
    let d = seen_by_a.detail.unwrap();
    assert_eq!((d.status.as_deref(), d.in_session), (Some("mixing"), Some(InSession::Anonymous)));
    let c_to_b = client::open_session(&client_to(&c, &b), &ub).await.unwrap();
    let seen_by_c = client::presence(&c_to_b).await.unwrap().unwrap();
    assert_eq!((seen_by_c.state, seen_by_c.detail), (Presence::Busy, None));

    // b answers; a was offline, so b's message waits in b's queue and a pulls it later
    b.contacts.compose(&ua, text("hey Ana"), now + 2).unwrap();
    assert_eq!(client::pull(&a.contacts, &a_to_b, &ub).await.unwrap(), 1);
    assert_eq!(a.contacts.conversation(&ub).unwrap().entries().len(), 2);
    assert_eq!(client::pull(&a.contacts, &a_to_b, &ub).await.unwrap(), 0, "nothing new");

    // a reads b's message and b hears about it
    assert_eq!(client::send_read(&a.contacts, &a_to_b, &ub).await.unwrap(), 1);
    // (b's own message to a is now read by a)
    let b_view = b.contacts.conversation(&ua).unwrap();
    assert!(b_view.entries().iter().any(|e| e.msg.from == ub && e.delivery == Delivery::Read));

    // a message that claims to be from someone else is refused by the service
    let c_msg = {
        c.contacts.compose(&ub, text("from c"), now + 3).unwrap();
        c.contacts.outbox(&ub).remove(0)
    };
    let sneaky = weirdnet_contacts::service::Req::Deliver(c_msg);
    let err = a_to_b.call(&sneaky).await.unwrap_err();
    assert_eq!(code(&err), "wrong-sender");

    // b blocks a: the open session's next call and any new session are refused
    b.contacts.block(&ua, now + 4);
    assert_eq!(b.contacts.state_of(&ua), ContactState::Blocked);
    a.contacts.compose(&ub, text("are you there"), now + 5).unwrap();
    assert_eq!(client::flush(&a.contacts, &a_to_b, &ub).await.unwrap(), 0);
    let last = a.contacts.conversation(&ub).unwrap().entries().last().unwrap().delivery;
    assert_eq!(last, Delivery::Failed, "a refusal marks the message failed");
    assert!(a.contacts.outbox(&ub).is_empty(), "and it is not retried by itself");
    let again = client::open_session(&client_to(&a, &b), &ub).await;
    assert_eq!(code(&again.err().expect("a blocked caller cannot open a session")), "blocked");
    assert!(b.contacts.conversation(&ua).is_none());
}
