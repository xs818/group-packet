use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // 创建用户表
        manager
            .create_table(
                Table::create()
                    .table(User::Table)
                    .if_not_exists()
                    .col(pk_auto(User::Id))
                    .col(string(User::Username).null().comment("用户名")) // 用户名，可选
                    .col(string(User::DisplayName).null()) // 显示名称
                    .col(string(User::AvatarUrl).null()) // 头像URL
                    .col(string(User::Bio).null()) // 个人简介
                    .col(string(User::Email).null()) // 邮箱，可选
                    .col(string(User::TwitterHandle).null()) // Twitter账号
                    .col(string(User::DiscordHandle).null()) // Discord账号
                    .col(integer(User::Status).default(1)) // 1: 正常, 2: 禁用, 3: 待审核
                    .col(integer(User::Role).default(1)) // 1: 普通用户, 2: 商家, 3: 管理员, 4: 超级管理员
                    .col(integer(User::KycStatus).default(1)) // 1: 未认证, 2: 已认证, 3: 认证失败
                    .col(timestamp(User::LastLoginAt).null()) // 最后登录时间
                    .col(timestamp(User::CreatedAt))
                    .col(timestamp(User::UpdatedAt))
                    .col(text(User::Metadata).null()) // 额外信息
                    .to_owned(),
            )
            .await?;

        // 签名验证通过Redis缓存处理，不需要MySQL表
        // 只在Redis中存储nonce防重放和验证结果缓存

        // 用户会话由Redis管理，不需要MySQL表

        // 创建区块链配置表
        manager
            .create_table(
                Table::create()
                    .table(BlockchainConfig::Table)
                    .if_not_exists()
                    .col(pk_auto(BlockchainConfig::Id))
                    .col(string(BlockchainConfig::ChainId)) // 链ID，如 "1", "56", "137"
                    .col(string(BlockchainConfig::ChainName)) // 链名称，如 "Ethereum", "BSC", "Polygon"
                    .col(string(BlockchainConfig::ChainSymbol)) // 链符号，如 "ETH", "BNB", "MATIC"
                    .col(string(BlockchainConfig::RpcUrl)) // RPC节点URL
                    .col(string(BlockchainConfig::ExplorerUrl)) // 区块浏览器URL
                    .col(integer(BlockchainConfig::BlockTime)) // 平均出块时间（秒）
                    .col(integer(BlockchainConfig::Confirmations)) // 确认数要求
                    .col(integer(BlockchainConfig::Status).default(1)) // 1: 禁用, 2: 启用, 3: 维护中
                    .col(timestamp(BlockchainConfig::CreatedAt))
                    .col(timestamp(BlockchainConfig::UpdatedAt))
                    .to_owned(),
            )
            .await?;

        // 创建用户钱包表（支持多链）
        manager
            .create_table(
                Table::create()
                    .table(UserWallet::Table)
                    .if_not_exists()
                    .col(pk_auto(UserWallet::Id))
                    .col(integer(UserWallet::UserId)) // 用户ID，
                    .col(string(UserWallet::WalletAddress)) // 钱包地址
                    .col(string(UserWallet::ChainId)) // 链ID
                    .col(string(UserWallet::WalletType)) // 钱包类型：metamask, phantom, okx, ton等
                    .col(integer(UserWallet::IsPrimary)) // 是否为主钱包
                    .col(timestamp(UserWallet::ConnectedAt)) // 连接时间
                    .col(timestamp(UserWallet::LastUsedAt).null()) // 最后使用时间
                    .col(integer(UserWallet::Status)) // 1: 正常, 2: 禁用, 3xx: 已断开
                    .to_owned(),
            )
            .await?;

        // 创建用户权限表
        manager
            .create_table(
                Table::create()
                    .table(UserPermission::Table)
                    .if_not_exists()
                    .col(pk_auto(UserPermission::Id))
                    .col(integer(UserPermission::UserId)) // 用户ID，无外键约束
                    .col(string(UserPermission::Permission)) // 权限名称
                    .col(string(UserPermission::Resource).null()) // 资源类型
                    .col(string(UserPermission::Action).null()) // 操作类型
                    .col(timestamp(UserPermission::GrantedAt)) // 授权时间
                    .col(timestamp(UserPermission::ExpiresAt).null()) // 过期时间
                    .col(integer(UserPermission::Status).default(1)) // 1: 有效, 2: 已撤销, 3: 已过期
                    .to_owned(),
            )
            .await?;

        // 创建用户统计表
        manager
            .create_table(
                Table::create()
                    .table(UserStats::Table)
                    .if_not_exists()
                    .col(pk_auto(UserStats::Id))
                    .col(integer(UserStats::UserId)) // 用户ID，无外键约束
                    .col(integer(UserStats::ActivitiesCreated)) // 创建的活动数
                    .col(integer(UserStats::ActivitiesParticipated)) // 参与的活动数
                    .col(integer(UserStats::TotalSpent)) // 总消费金额
                    .col(integer(UserStats::TotalEarned)) // 总收益金额
                    .col(integer(UserStats::InvitesSent)) // 发送的邀请数
                    .col(integer(UserStats::InvitesAccepted)) // 被接受的邀请数
                    .col(integer(UserStats::SuccessRate)) // 成功率（百分比）
                    .col(timestamp(UserStats::LastUpdatedAt)) // 最后更新时间
                    .to_owned(),
            )
            .await?;

        // 创建拼团活动表
        manager
            .create_table(
                Table::create()
                    .table(GroupActivity::Table)
                    .if_not_exists()
                    .col(pk_auto(GroupActivity::Id))
                    .col(string(GroupActivity::Title))
                    .col(text(GroupActivity::Description))
                    .col(string(GroupActivity::ImageUrl))
                    .col(string(GroupActivity::NftAddress).null())
                    .col(integer(GroupActivity::CreatorId)) // 创建者用户ID，无外键约束
                    .col(string(GroupActivity::TokenAddress))
                    .col(string(GroupActivity::TokenSymbol))
                    .col(decimal_len(GroupActivity::InitialPrice, 18, 8))
                    .col(decimal_len(GroupActivity::MinParticipants, 10, 0))
                    .col(decimal_len(GroupActivity::MaxParticipants, 10, 0))
                    .col(decimal_len(GroupActivity::InviteRewardPercent, 5, 2))
                    .col(timestamp(GroupActivity::StartTime))
                    .col(timestamp(GroupActivity::EndTime))
                    .col(timestamp(GroupActivity::CreatedAt))
                    .col(timestamp(GroupActivity::UpdatedAt))
                    .col(integer(GroupActivity::Status).default(1)) // 1: 进行中, 2: 成功, 3: 失败, 4: 已取消
                    .col(integer(GroupActivity::ActivityType).default(1)) // 1: 链上资产, 2: 链下权益, 3: 实体服务
                    .col(string(GroupActivity::ShareCode).unique_key())
                    .col(text(GroupActivity::Metadata).null()) // JSON格式存储额外信息
                    .to_owned(),
            )
            .await?;

        manager
            .get_connection()
            .execute_unprepared("ALTER TABLE user AUTO_INCREMENT = 2000001;")
            .await?;

        // 创建阶梯定价表
        manager
            .create_table(
                Table::create()
                    .table(TierPricing::Table)
                    .if_not_exists()
                    .col(pk_auto(TierPricing::Id))
                    .col(integer(TierPricing::ActivityId)) // 活动ID，无外键约束
                    .col(integer(TierPricing::TierLevel)) // 阶梯等级 1-5
                    .col(decimal_len(TierPricing::MinParticipants, 10, 0))
                    .col(decimal_len(TierPricing::MaxParticipants, 10, 0))
                    .col(decimal_len(TierPricing::Price, 18, 8))
                    .col(timestamp(TierPricing::CreatedAt))
                    .to_owned(),
            )
            .await?;

        // 创建用户参与表
        manager
            .create_table(
                Table::create()
                    .table(UserParticipation::Table)
                    .if_not_exists()
                    .col(pk_auto(UserParticipation::Id))
                    .col(integer(UserParticipation::ActivityId)) // 活动ID，无外键约束
                    .col(string(UserParticipation::UserAddress))
                    .col(string(UserParticipation::TransactionHash))
                    .col(decimal_len(UserParticipation::PaidAmount, 18, 8))
                    .col(decimal_len(UserParticipation::FinalPrice, 18, 8))
                    .col(decimal_len(UserParticipation::RefundAmount, 18, 8))
                    .col(integer(UserParticipation::TierLevel)) // 参与时的阶梯等级
                    .col(integer(UserParticipation::InviterId).null()) // 邀请人ID，无外键约束
                    .col(timestamp(UserParticipation::JoinedAt))
                    .col(timestamp(UserParticipation::RefundedAt).null())
                    .col(integer(UserParticipation::Status).default(1)) // 1: 参与中, 2: 成功, 3: 已退款
                    .col(text(UserParticipation::Metadata).null())
                    .to_owned(),
            )
            .await?;

        // 创建邀请关系表
        manager
            .create_table(
                Table::create()
                    .table(InvitationRelation::Table)
                    .if_not_exists()
                    .col(pk_auto(InvitationRelation::Id))
                    .col(integer(InvitationRelation::ActivityId)) // 活动ID，无外键约束
                    .col(integer(InvitationRelation::InviterId)) // 邀请人ID，无外键约束
                    .col(integer(InvitationRelation::InviteeId)) // 被邀请人ID，无外键约束
                    .col(string(InvitationRelation::InviteCode))
                    .col(timestamp(InvitationRelation::CreatedAt))
                    .col(timestamp(InvitationRelation::UsedAt).null())
                    .col(integer(InvitationRelation::Status).default(1)) // 1: 未使用, 2: 已使用, 3: 已过期
                    .to_owned(),
            )
            .await?;

        // 创建交易记录表
        manager
            .create_table(
                Table::create()
                    .table(Transaction::Table)
                    .if_not_exists()
                    .col(pk_auto(Transaction::Id))
                    .col(integer(Transaction::ActivityId)) // 活动ID，无外键约束
                    .col(integer(Transaction::ParticipationId).null()) // 参与记录ID，无外键约束
                    .col(string(Transaction::TransactionHash).unique_key())
                    .col(string(Transaction::FromAddress))
                    .col(string(Transaction::ToAddress))
                    .col(decimal_len(Transaction::Amount, 18, 8))
                    .col(string(Transaction::TokenAddress))
                    .col(integer(Transaction::BlockNumber))
                    .col(timestamp(Transaction::BlockTime))
                    .col(integer(Transaction::TransactionType).default(1)) // 1: 参与支付, 2: 退款, 3: 奖励发放, 4: 手续费
                    .col(integer(Transaction::Status).default(1)) // 1: 待确认, 2: 已确认, 3: 失败
                    .col(timestamp(Transaction::CreatedAt))
                    .col(text(Transaction::Metadata).null())
                    .to_owned(),
            )
            .await?;

        // 创建退款记录表
        manager
            .create_table(
                Table::create()
                    .table(Refund::Table)
                    .if_not_exists()
                    .col(pk_auto(Refund::Id))
                    .col(integer(Refund::ActivityId)) // 活动ID，无外键约束
                    .col(integer(Refund::ParticipationId)) // 参与记录ID，无外键约束
                    .col(string(Refund::TransactionHash))
                    .col(decimal_len(Refund::RefundAmount, 18, 8))
                    .col(string(Refund::RefundReason))
                    .col(timestamp(Refund::RefundedAt))
                    .col(integer(Refund::Status).default(1)) // 1: 处理中, 2: 成功, 3: 失败
                    .col(text(Refund::Metadata).null())
                    .to_owned(),
            )
            .await?;

        // 创建奖励记录表
        manager
            .create_table(
                Table::create()
                    .table(Reward::Table)
                    .if_not_exists()
                    .col(pk_auto(Reward::Id))
                    .col(integer(Reward::ActivityId)) // 活动ID，无外键约束
                    .col(integer(Reward::InviterId)) // 邀请人ID，无外键约束
                    .col(integer(Reward::InviteeId)) // 被邀请人ID，无外键约束
                    .col(string(Reward::TransactionHash))
                    .col(decimal_len(Reward::RewardAmount, 18, 8))
                    .col(decimal_len(Reward::RewardPercent, 5, 2))
                    .col(timestamp(Reward::RewardedAt))
                    .col(integer(Reward::Status).default(1)) // 1: 待发放, 2: 已发放, 3: 发放失败
                    .col(text(Reward::Metadata).null())
                    .to_owned(),
            )
            .await?;

        // 创建索引
        // 用户相关索引
        manager
            .create_index(
                Index::create()
                    .name("idx_user_status")
                    .table(User::Table)
                    .col(User::Status)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_user_role")
                    .table(User::Table)
                    .col(User::Role)
                    .to_owned(),
            )
            .await?;

        // 签名相关索引已移除，使用Redis缓存

        // 区块链配置索引
        manager
            .create_index(
                Index::create()
                    .name("idx_blockchain_chain_id")
                    .table(BlockchainConfig::Table)
                    .col(BlockchainConfig::ChainId)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_blockchain_status")
                    .table(BlockchainConfig::Table)
                    .col(BlockchainConfig::Status)
                    .to_owned(),
            )
            .await?;

        // 用户钱包索引
        manager
            .create_index(
                Index::create()
                    .name("idx_user_wallet_user")
                    .table(UserWallet::Table)
                    .col(UserWallet::UserId)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_user_wallet_address")
                    .table(UserWallet::Table)
                    .col(UserWallet::WalletAddress)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_user_wallet_chain")
                    .table(UserWallet::Table)
                    .col(UserWallet::ChainId)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_user_wallet_primary")
                    .table(UserWallet::Table)
                    .col(UserWallet::IsPrimary)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_user_permission_user")
                    .table(UserPermission::Table)
                    .col(UserPermission::UserId)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_user_stats_user")
                    .table(UserStats::Table)
                    .col(UserStats::UserId)
                    .to_owned(),
            )
            .await?;

        // 拼团活动相关索引
        manager
            .create_index(
                Index::create()
                    .name("idx_group_activity_status")
                    .table(GroupActivity::Table)
                    .col(GroupActivity::Status)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_group_activity_creator")
                    .table(GroupActivity::Table)
                    .col(GroupActivity::CreatorId)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_participation_user")
                    .table(UserParticipation::Table)
                    .col(UserParticipation::UserAddress)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_participation_activity")
                    .table(UserParticipation::Table)
                    .col(UserParticipation::ActivityId)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_transaction_hash")
                    .table(Transaction::Table)
                    .col(Transaction::TransactionHash)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_invitation_code")
                    .table(InvitationRelation::Table)
                    .col(InvitationRelation::InviteCode)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_group_activity_share_code")
                    .table(GroupActivity::Table)
                    .col(GroupActivity::ShareCode)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_tier_pricing_activity")
                    .table(TierPricing::Table)
                    .col(TierPricing::ActivityId)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_participation_inviter")
                    .table(UserParticipation::Table)
                    .col(UserParticipation::InviterId)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_invitation_activity")
                    .table(InvitationRelation::Table)
                    .col(InvitationRelation::ActivityId)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_transaction_activity")
                    .table(Transaction::Table)
                    .col(Transaction::ActivityId)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_refund_activity")
                    .table(Refund::Table)
                    .col(Refund::ActivityId)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_reward_activity")
                    .table(Reward::Table)
                    .col(Reward::ActivityId)
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // 删除表（按依赖关系逆序删除）
        manager
            .drop_table(Table::drop().table(Reward::Table).to_owned())
            .await?;

        manager
            .drop_table(Table::drop().table(Refund::Table).to_owned())
            .await?;

        manager
            .drop_table(Table::drop().table(Transaction::Table).to_owned())
            .await?;

        manager
            .drop_table(Table::drop().table(InvitationRelation::Table).to_owned())
            .await?;

        manager
            .drop_table(Table::drop().table(UserParticipation::Table).to_owned())
            .await?;

        manager
            .drop_table(Table::drop().table(TierPricing::Table).to_owned())
            .await?;

        manager
            .drop_table(Table::drop().table(GroupActivity::Table).to_owned())
            .await?;

        // 删除用户相关表
        manager
            .drop_table(Table::drop().table(UserStats::Table).to_owned())
            .await?;

        manager
            .drop_table(Table::drop().table(UserPermission::Table).to_owned())
            .await?;

        manager
            .drop_table(Table::drop().table(UserWallet::Table).to_owned())
            .await?;

        manager
            .drop_table(Table::drop().table(BlockchainConfig::Table).to_owned())
            .await?;

        // 签名表已移除，使用Redis缓存

        manager
            .drop_table(Table::drop().table(User::Table).to_owned())
            .await?;

        Ok(())
    }
}

// 用户表
#[derive(DeriveIden)]
enum User {
    Table,
    Id,
    Username,
    DisplayName,
    AvatarUrl,
    Bio,
    Email,
    TwitterHandle,
    DiscordHandle,
    Status,
    Role,
    KycStatus,
    LastLoginAt,
    CreatedAt,
    UpdatedAt,
    Metadata,
}

// 区块链配置表
#[derive(DeriveIden)]
enum BlockchainConfig {
    Table,
    Id,
    ChainId,
    ChainName,
    ChainSymbol,
    RpcUrl,
    ExplorerUrl,
    BlockTime,
    Confirmations,
    Status,
    CreatedAt,
    UpdatedAt,
}

// 用户钱包表
#[derive(DeriveIden)]
enum UserWallet {
    Table,
    Id,
    UserId,
    WalletAddress,
    ChainId,
    WalletType,
    IsPrimary,
    ConnectedAt,
    LastUsedAt,
    Status,
}

// 用户权限表
#[derive(DeriveIden)]
enum UserPermission {
    Table,
    Id,
    UserId,
    Permission,
    Resource,
    Action,
    GrantedAt,
    ExpiresAt,
    Status,
}

// 用户统计表
#[derive(DeriveIden)]
enum UserStats {
    Table,
    Id,
    UserId,
    ActivitiesCreated,
    ActivitiesParticipated,
    TotalSpent,
    TotalEarned,
    InvitesSent,
    InvitesAccepted,
    SuccessRate,
    LastUpdatedAt,
}

// 拼团活动表
#[derive(DeriveIden)]
enum GroupActivity {
    Table,
    Id,
    Title,
    Description,
    ImageUrl,
    NftAddress,
    CreatorId,
    TokenAddress,
    TokenSymbol,
    InitialPrice,
    MinParticipants,
    MaxParticipants,
    InviteRewardPercent,
    StartTime,
    EndTime,
    CreatedAt,
    UpdatedAt,
    Status,
    ActivityType,
    ShareCode,
    Metadata,
}

// 阶梯定价表
#[derive(DeriveIden)]
enum TierPricing {
    Table,
    Id,
    ActivityId,
    TierLevel,
    MinParticipants,
    MaxParticipants,
    Price,
    CreatedAt,
}

// 用户参与表
#[derive(DeriveIden)]
enum UserParticipation {
    Table,
    Id,
    ActivityId,
    UserAddress,
    TransactionHash,
    PaidAmount,
    FinalPrice,
    RefundAmount,
    TierLevel,
    InviterId,
    JoinedAt,
    RefundedAt,
    Status,
    Metadata,
}

// 邀请关系表
#[derive(DeriveIden)]
enum InvitationRelation {
    Table,
    Id,
    ActivityId,
    InviterId,
    InviteeId,
    InviteCode,
    CreatedAt,
    UsedAt,
    Status,
}

// 交易记录表
#[derive(DeriveIden)]
enum Transaction {
    Table,
    Id,
    ActivityId,
    ParticipationId,
    TransactionHash,
    FromAddress,
    ToAddress,
    Amount,
    TokenAddress,
    BlockNumber,
    BlockTime,
    TransactionType,
    Status,
    CreatedAt,
    Metadata,
}

// 退款记录表
#[derive(DeriveIden)]
enum Refund {
    Table,
    Id,
    ActivityId,
    ParticipationId,
    TransactionHash,
    RefundAmount,
    RefundReason,
    RefundedAt,
    Status,
    Metadata,
}

// 奖励记录表
#[derive(DeriveIden)]
enum Reward {
    Table,
    Id,
    ActivityId,
    InviterId,
    InviteeId,
    TransactionHash,
    RewardAmount,
    RewardPercent,
    RewardedAt,
    Status,
    Metadata,
}
