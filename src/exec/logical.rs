use crate::ast::node::{Logical, LogicalOp, Sequence};
use crate::error::ExecError;
use crate::exec::executor::Executor;
use crate::job::JobControl;
use crate::util::env::Env;

pub fn execute_logical(
    exec: &Executor,
    node: &Logical,
    env: &mut Env,
    jc: &mut JobControl,
) -> Result<i32, ExecError> {
    let left = exec.execute(&node.left, env, jc)?;
    match node.op {
        LogicalOp::And => {
            if left == 0 {
                exec.execute(&node.right, env, jc)
            } else {
                Ok(left)
            }
        }
        LogicalOp::Or => {
            if left != 0 {
                exec.execute(&node.right, env, jc)
            } else {
                Ok(left)
            }
        }
    }
}

pub fn execute_sequence(
    exec: &Executor,
    node: &Sequence,
    env: &mut Env,
    jc: &mut JobControl,
) -> Result<i32, ExecError> {
    let mut last = 0;
    for cmd in &node.commands {
        last = exec.execute(cmd, env, jc)?;
    }
    Ok(last)
}
