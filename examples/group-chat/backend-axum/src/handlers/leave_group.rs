use group_chat_contract::{GroupEvent, GroupServerFrame};

pub fn leave_group(name: String) -> (GroupServerFrame, GroupServerFrame) {
    let reply = GroupServerFrame::Ok { id: "leave".into() };
    let event = GroupServerFrame::Event {
        event: GroupEvent::MemberLeft { name },
    };
    (reply, event)
}
