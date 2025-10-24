# 区块链拼团红包数据库设计

## 概述

本文档描述了区块链拼团红包系统的数据库设计，支持链上数字资产、链下数字权益和实体服务的拼团功能。

## 核心表结构

### 1. 拼团活动表 (group_activities)

存储拼团活动的基本信息。

| 字段名 | 类型 | 说明 | 约束 |
|--------|------|------|------|
| id | BIGINT | 主键 | PK, AUTO_INCREMENT |
| title | VARCHAR(255) | 活动标题 | NOT NULL |
| description | TEXT | 活动描述 | NOT NULL |
| image_url | VARCHAR(500) | 产品图片URL | NOT NULL |
| nft_address | VARCHAR(42) | NFT合约地址 | NULL |
| creator_address | VARCHAR(42) | 创建者钱包地址 | NOT NULL |
| token_address | VARCHAR(42) | 支付代币合约地址 | NOT NULL |
| token_symbol | VARCHAR(20) | 代币符号 | NOT NULL |
| initial_price | DECIMAL(18,8) | 初始单价 | NOT NULL |
| min_participants | DECIMAL(10,0) | 最少参与人数 | NOT NULL |
| max_participants | DECIMAL(10,0) | 最多参与人数 | NOT NULL |
| invite_reward_percent | DECIMAL(5,2) | 邀请奖励百分比 | NOT NULL |
| start_time | TIMESTAMP | 开始时间 | NOT NULL |
| end_time | TIMESTAMP | 结束时间 | NOT NULL |
| created_at | TIMESTAMP | 创建时间 | NOT NULL |
| updated_at | TIMESTAMP | 更新时间 | NOT NULL |
| status | INT | 活动状态 | 0:进行中 1:成功 2:失败 3:已取消 |
| activity_type | INT | 活动类型 | 0:链上资产 1:链下权益 2:实体服务 |
| share_code | VARCHAR(32) | 分享码 | UNIQUE |
| metadata | JSON | 额外信息 | NULL |

### 2. 阶梯定价表 (tier_pricing)

存储阶梯定价规则，支持1-5层阶梯。

| 字段名 | 类型 | 说明 | 约束 |
|--------|------|------|------|
| id | BIGINT | 主键 | PK, AUTO_INCREMENT |
| activity_id | BIGINT | 活动ID | FK, NOT NULL |
| tier_level | INT | 阶梯等级 | 1-5 |
| min_participants | DECIMAL(10,0) | 最少参与人数 | NOT NULL |
| max_participants | DECIMAL(10,0) | 最多参与人数 | NULL |
| price | DECIMAL(18,8) | 阶梯价格 | NOT NULL |
| created_at | TIMESTAMP | 创建时间 | NOT NULL |

### 3. 用户参与表 (user_participations)

存储用户参与拼团的记录。

| 字段名 | 类型 | 说明 | 约束 |
|--------|------|------|------|
| id | BIGINT | 主键 | PK, AUTO_INCREMENT |
| activity_id | BIGINT | 活动ID | FK, NOT NULL |
| user_address | VARCHAR(42) | 用户钱包地址 | NOT NULL |
| transaction_hash | VARCHAR(66) | 支付交易哈希 | NOT NULL |
| paid_amount | DECIMAL(18,8) | 支付金额 | NOT NULL |
| final_price | DECIMAL(18,8) | 最终结算价格 | NOT NULL |
| refund_amount | DECIMAL(18,8) | 退款金额 | DEFAULT 0 |
| tier_level | INT | 参与时的阶梯等级 | NOT NULL |
| inviter_id | BIGINT | 邀请人ID | FK, NULL |
| joined_at | TIMESTAMP | 参与时间 | NOT NULL |
| refunded_at | TIMESTAMP | 退款时间 | NULL |
| status | INT | 参与状态 | 0:参与中 1:成功 2:已退款 |
| metadata | JSON | 额外信息 | NULL |

### 4. 邀请关系表 (invitation_relations)

存储用户邀请关系。

| 字段名 | 类型 | 说明 | 约束 |
|--------|------|------|------|
| id | BIGINT | 主键 | PK, AUTO_INCREMENT |
| activity_id | BIGINT | 活动ID | FK, NOT NULL |
| inviter_id | BIGINT | 邀请人ID | FK, NOT NULL |
| invitee_id | BIGINT | 被邀请人ID | FK, NOT NULL |
| invite_code | VARCHAR(32) | 邀请码 | NOT NULL |
| created_at | TIMESTAMP | 创建时间 | NOT NULL |
| used_at | TIMESTAMP | 使用时间 | NULL |
| status | INT | 邀请状态 | 0:未使用 1:已使用 2:已过期 |

### 5. 交易记录表 (transactions)

存储所有区块链交易记录。

| 字段名 | 类型 | 说明 | 约束 |
|--------|------|------|------|
| id | BIGINT | 主键 | PK, AUTO_INCREMENT |
| activity_id | BIGINT | 活动ID | FK, NOT NULL |
| participation_id | BIGINT | 参与记录ID | FK, NULL |
| transaction_hash | VARCHAR(66) | 交易哈希 | UNIQUE |
| from_address | VARCHAR(42) | 发送方地址 | NOT NULL |
| to_address | VARCHAR(42) | 接收方地址 | NOT NULL |
| amount | DECIMAL(18,8) | 交易金额 | NOT NULL |
| token_address | VARCHAR(42) | 代币合约地址 | NOT NULL |
| block_number | BIGINT | 区块号 | NOT NULL |
| block_time | TIMESTAMP | 区块时间 | NOT NULL |
| transaction_type | INT | 交易类型 | 0:参与支付 1:退款 2:奖励发放 3:手续费 |
| status | INT | 交易状态 | 0:待确认 1:已确认 2:失败 |
| created_at | TIMESTAMP | 创建时间 | NOT NULL |
| metadata | JSON | 额外信息 | NULL |

### 6. 退款记录表 (refunds)

存储退款记录。

| 字段名 | 类型 | 说明 | 约束 |
|--------|------|------|------|
| id | BIGINT | 主键 | PK, AUTO_INCREMENT |
| activity_id | BIGINT | 活动ID | FK, NOT NULL |
| participation_id | BIGINT | 参与记录ID | FK, NOT NULL |
| transaction_hash | VARCHAR(66) | 退款交易哈希 | NOT NULL |
| refund_amount | DECIMAL(18,8) | 退款金额 | NOT NULL |
| refund_reason | VARCHAR(255) | 退款原因 | NOT NULL |
| refunded_at | TIMESTAMP | 退款时间 | NOT NULL |
| status | INT | 退款状态 | 0:处理中 1:成功 2:失败 |
| metadata | JSON | 额外信息 | NULL |

### 7. 奖励记录表 (rewards)

存储邀请奖励记录。

| 字段名 | 类型 | 说明 | 约束 |
|--------|------|------|------|
| id | BIGINT | 主键 | PK, AUTO_INCREMENT |
| activity_id | BIGINT | 活动ID | FK, NOT NULL |
| inviter_id | BIGINT | 邀请人ID | FK, NOT NULL |
| invitee_id | BIGINT | 被邀请人ID | FK, NOT NULL |
| transaction_hash | VARCHAR(66) | 奖励交易哈希 | NOT NULL |
| reward_amount | DECIMAL(18,8) | 奖励金额 | NOT NULL |
| reward_percent | DECIMAL(5,2) | 奖励百分比 | NOT NULL |
| rewarded_at | TIMESTAMP | 奖励时间 | NOT NULL |
| status | INT | 奖励状态 | 0:待发放 1:已发放 2:发放失败 |
| metadata | JSON | 额外信息 | NULL |

## 业务逻辑说明

### 拼团流程

1. **创建拼团活动**
   - 用户填写活动信息，系统生成唯一的share_code
   - 创建阶梯定价规则（1-5层）
   - 活动状态初始为0（进行中）

2. **用户参与拼团**
   - 用户通过分享链接或扫码进入
   - 使用数字钱包支付当前阶梯价格
   - 记录参与信息，生成邀请码
   - 更新当前参与人数和阶梯等级

3. **拼团成功结算**
   - 达到目标人数时，按最终阶梯价格结算
   - 计算差价并退还用户
   - 发放邀请奖励
   - 转移NFT或生成兑换码

4. **拼团失败退款**
   - 未达到最低参与人数时，所有参与者可申请退款
   - 原路返回支付金额

### 阶梯定价逻辑

- 用户参与时按当前阶梯价格支付（实时锁价）
- 拼团结束时按最终达到的最高阶梯价格结算
- 差价 = 用户支付价格 - 最终阶梯价格
- 如果差价为正数，退还差价；如果为负数，不额外收费

### 邀请奖励机制

- 每成功邀请一人参与，邀请人获得奖励
- 奖励金额 = 被邀请人支付金额 × 邀请奖励百分比
- 奖励在拼团成功时统一发放

## 索引设计

- `idx_group_activity_status`: 按活动状态查询
- `idx_group_activity_creator`: 按创建者查询
- `idx_participation_user`: 按用户地址查询参与记录
- `idx_participation_activity`: 按活动查询参与记录
- `idx_transaction_hash`: 按交易哈希查询
- `idx_invitation_code`: 按邀请码查询

## 扩展性考虑

1. **多链支持**: 通过token_address字段支持不同区块链
2. **多代币支持**: 支持不同的支付代币
3. **活动类型扩展**: 通过activity_type和metadata字段支持新的活动类型
4. **复杂定价规则**: 通过tier_pricing表支持更复杂的定价策略
5. **数据分析**: 通过transaction和participation表支持详细的数据分析
