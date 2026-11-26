use group_chat_contract::{GroupEvent, GroupServerFrame};

pub fn join_group(member: String) -> (String, GroupServerFrame, GroupServerFrame) {
    let reply = GroupServerFrame::Joined {
        id: "join".into(),
        member: member.clone(),
    };
    let event = GroupServerFrame::Event {
        event: GroupEvent::MemberJoined { name: member.clone() },
    };
    (member, reply, event)
}
