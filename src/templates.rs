use crate::{config::*, instr::InstructionClass, misc::SectionKind, mnemonic::AsmMnemonic};


pub struct Templates;

impl Templates {
    pub fn fun_noop_whole_binary() -> Configuration {
        Configuration {
            app_path: "binary.exe".into(),

            actions: vec![
                Action {
                    name: "traverse and noop".into(),
                    on_success: SuccessBehavior::Repeat(Some(100)),
                    on_failure: FailureBehavior::Skip,
                    steps: vec![
                        StepSpec::StepForward(PredicateSpec::All(vec![])),
                        StepSpec::Patch(PatchSpec {
                            kind: PatchType::Nop,
                            target: PatchTarget::Current,
                            value: None,
                        }),
                    ],
                },
            ]
        }
    }

    pub fn disable_ban_list() -> Configuration {
        Configuration {
            app_path: "%LOCALAPPDATA%\\LOA Logs\\LOA Logs.exe".into(),

            actions: vec![
                Action {
                    name: "disable ban list".into(),
                    on_success: SuccessBehavior::Repeat(Some(1)),
                    on_failure: FailureBehavior::Skip,
                    steps: vec![
                        StepSpec::StepForward(PredicateSpec::All(vec![
                            PredicateSpec::Instr(AsmMnemonic::Lea), 
                            PredicateSpec::MemRegion(SectionKind::Rdata),
                            PredicateSpec::StringAtPointerAddress("invalid character id in ban list:".into())
                        ])),
                        StepSpec::StepBackward(PredicateSpec::InstrClass(InstructionClass::ConditionalJump)),
                        StepSpec::Patch(PatchSpec {
                            kind: PatchType::Nop,
                            target: PatchTarget::Current,
                            value: None
                        })
                    ]
                },
                Action {
                    name: "fraud link".into(),
                    on_success: SuccessBehavior::Repeat(None),
                    on_failure: FailureBehavior::Skip,
                    steps: vec![
                        StepSpec::StepForward(PredicateSpec::All(vec![
                            PredicateSpec::Instr(AsmMnemonic::Lea),
                            PredicateSpec::MemRegion(SectionKind::Rdata),
                            PredicateSpec::StringAtAddress("https://snow.xyz/loa-logs/bans.json".into())
                        ])),
                        StepSpec::Patch(PatchSpec {
                            kind: PatchType::Replace,
                            target: PatchTarget::StringAtCurrent,
                            value: Some("https://snow.xyz/loa-logs/meme.json".into())
                        })
                    ]
                }
            ]
        }
    }
}