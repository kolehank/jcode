use super::CompactionManager;
use crate::message::Message;

impl CompactionManager {
    /// 仅根据观测 token 计算当前上下文用量。
    pub fn context_usage(&self) -> f32 {
        self.effective_token_count() as f32 / self.token_budget as f32
    }

    /// 使用调用方消息列表计算当前上下文用量。
    pub fn context_usage_with(&self, all_messages: &[Message]) -> f32 {
        self.effective_token_count_with(all_messages) as f32 / self.token_budget as f32
    }

    /// 忽略操作者软上限，按模型真实窗口计算用量，仅供同步硬压缩使用。
    pub fn hard_context_usage_with(&self, all_messages: &[Message]) -> f32 {
        let hard = self.model_token_budget.max(self.token_budget).max(1);
        self.effective_token_count_with(all_messages) as f32 / hard as f32
    }
}
