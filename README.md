# Group Packet - 拼团功能后端服务

[![Rust](https://img.shields.io/badge/rust-1.80+-orange.svg)](https://www.rust-lang.org/)
[![Axum](https://img.shields.io/badge/axum-0.7-blue.svg)](https://github.com/tokio-rs/axum)
[![SeaORM](https://img.shields.io/badge/sea--orm-1.1-green.svg)](https://github.com/SeaQL/sea-orm)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

一个基于 Rust 和 Axum 框架构建的高性能拼团功能后端服务，支持多区块链网络、实时状态推送和完整的图片处理功能。

## ✨ 核心功能

### 🎯 拼团管理
- **分步创建流程**: 4步式拼团创建（会话初始化 → 产品信息 → 拼团规则 → 创建活动）
- **阶梯定价**: 支持基于参与人数的动态定价规则
- **实时状态推送**: 基于 SSE 的实时拼团状态更新
- **邀请奖励**: 完整的邀请关系和奖励机制

### 🔗 区块链支持
- **多链支持**: 同时支持 EVM 兼容链和 Solana 网络
- **钱包集成**: 支持用户钱包地址管理和验证
- **交易处理**: 完整的交易记录和状态跟踪

### 📸 媒体处理
- **图片上传**: 支持多种格式的图片上传（JPEG、PNG、GIF、WebP）
- **文件管理**: 完整的图片信息管理和删除功能
- **存储优化**: 本地存储 + CDN 扩展支持

### 🔐 安全认证
- **JWT 认证**: 基于 JWT 的用户身份验证
- **权限控制**: 细粒度的用户权限管理
- **数据验证**: 严格的输入参数验证和过滤

## 🏗️ 技术架构

### 技术栈
- **后端框架**: [Axum](https://github.com/tokio-rs/axum) - 高性能异步 Web 框架
- **数据库**: [SeaORM](https://github.com/SeaQL/sea-orm) - 异步 ORM
- **缓存**: Redis - 会话管理和数据缓存
- **区块链**: Alloy (EVM) + Solana SDK
- **日志**: Tracing - 结构化日志记录
- **配置**: YAML 配置文件 + 环境变量

### 项目结构
```
group-packet/
├── src/
│   ├── app.rs                 # 应用主入口
│   ├── main.rs               # 程序入口点
│   ├── lib.rs                # 库文件
│   ├── config/               # 配置管理
│   ├── entity/               # 数据库实体
│   ├── dto/                  # 数据传输对象
│   ├── handler/              # 请求处理器
│   ├── router/               # 路由配置
│   ├── midle_ware/           # 中间件
│   ├── cache/                # 缓存管理
│   ├── chain/                # 区块链集成
│   ├── common/               # 公共工具
│   └── util/                 # 工具函数
├── migration/                # 数据库迁移
├── config/                   # 配置文件
├── data/                     # 数据目录
└── docs/                     # 文档
```

## 🚀 快速开始

### 环境要求
- Rust 1.80+
- MySQL 8.0+
- Redis 6.0+

### 安装步骤

1. **克隆项目**
```bash
git clone https://github.com/your-username/group-packet.git
cd group-packet
```

2. **安装依赖**
```bash
# 安装 Rust 依赖
cargo build

# 安装 SeaORM CLI
make install
```

3. **配置环境**
```bash
# 复制环境变量模板
cp .env.example .env

# 编辑环境变量文件，设置强密码和密钥
nano .env
```

4. **配置数据库**
```bash
# 编辑 .env 文件
DATABASE_URL=mysql://username:password@localhost:3306/group_packet
REDIS_URL=redis://127.0.0.1:6379
```

5. **运行数据库迁移**
```bash
make migrate
```

6. **启动服务**
```bash
# 开发模式
cargo run

# 生产模式
cargo build --release
./target/release/group-packet
```

### 使用 Docker (推荐) 🐳

**一键启动整个应用栈：**

```bash
# 方法1: 使用启动脚本 (最简单)
./start.sh

# 方法2: 手动启动
docker-compose up -d

# 查看服务状态
docker-compose ps

# 查看日志
docker-compose logs -f

# 停止服务
docker-compose down
```

**Docker 部署优势：**
- ✅ 一键启动，无需复杂配置
- ✅ 环境隔离，避免依赖冲突
- ✅ 支持水平扩展
- ✅ 开发和生产环境一致
- ✅ 包含 Nginx 反向代理
- ✅ 自动健康检查

**Docker 服务说明：**
- `group-packet`: 主应用服务 (端口 7001)
- `db`: MySQL 数据库 (端口 3306)
- `redis`: Redis 缓存 (端口 6379)
- `nginx`: Nginx 反向代理 (端口 80)

## 📚 API 文档

### 核心接口

#### 拼团管理
- `POST /api/v1/group/init` - 初始化拼团会话
- `POST /api/v1/group/product` - 保存产品信息
- `POST /api/v1/group/rules` - 设置拼团规则
- `POST /api/v1/group/create` - 创建拼团活动
- `POST /api/v1/group/join` - 参加拼团
- `GET /api/v1/group/session/{sessionId}` - 查询会话状态

#### 图片管理
- `POST /api/v1/group/upload-image` - 上传图片
- `GET /api/v1/group/image/{imageId}` - 获取图片信息
- `DELETE /api/v1/group/image/{imageId}` - 删除图片

#### 实时推送
- `GET /api/v1/group/stream/{activityId}` - SSE 实时推送
- `GET /api/v1/group/connections/{activityId}` - 查询连接状态

## 🔧 配置说明

### 服务器配置
```yaml
server:
  domain: localhost:7001
  port: 7001
  host: 0.0.0.0
  static_dir: data/static
  upload_dir: data/upload
  middlewares:
    cors:
      enable: true
      allow_origins:
        - http://localhost:4000
    compression:
      enable: true
    timeout_request:
      enable: true
      timeout: 5000
```

### 数据库配置
```yaml
database:
  uri: mysql://root:password@127.0.0.1:3306/group_packet
  enable_logging: false
  connect_timeout: 5000
  min_connections: 1
  max_connections: 10
  auto_migrate: true
```

### 缓存配置
```yaml
cache:
  cache_type: redis
  namespace: group_packet
  pool_size: 12
  url: redis://127.0.0.1:6379
```

## 🧪 测试

### 运行测试
```bash
# 运行所有测试
cargo test

# 运行特定测试
cargo test test_group_creation

# 运行集成测试
cargo test --test integration_tests
```

### 测试 SSE 功能
```bash
# 启动服务
cargo run

# 在浏览器中打开测试页面
open test_sse.html
```

## 📊 性能优化

### 缓存策略
- **会话数据**: Redis 存储 24 小时
- **图片信息**: Redis 存储 7 天
- **数据库连接池**: 最大 10 个连接

### 中间件优化
- **压缩**: Gzip 压缩响应数据
- **超时**: 请求超时保护
- **CORS**: 跨域请求支持
- **日志**: 结构化日志记录

## 🔒 安全特性

### 认证与授权
- JWT Token 认证
- 用户权限管理
- API 访问控制

### 数据安全
- 输入参数验证
- SQL 注入防护
- XSS 攻击防护
- 文件上传安全验证

### 区块链安全
- 交易哈希验证
- 钱包地址验证
- 智能合约交互安全

## 🚀 部署

### Docker 部署 (推荐) 🐳

**一键部署整个应用栈：**

```bash
# 1. 克隆项目
git clone https://github.com/your-username/group-packet.git
cd group-packet

# 2. 配置环境变量
cp .env.example .env
# 编辑 .env 文件，设置数据库密码等

# 3. 启动服务
docker-compose up -d

# 4. 查看服务状态
docker-compose ps

# 5. 查看日志
docker-compose logs -f group-packet
```

**Docker 命令参考：**
```bash
# 启动服务
docker-compose up -d

# 停止服务
docker-compose down

# 重启服务
docker-compose restart

# 查看日志
docker-compose logs -f

# 进入容器
docker-compose exec group-packet bash

# 更新服务
docker-compose pull
docker-compose up -d
```

**Docker 部署优势：**
- ✅ 一键启动，无需复杂配置
- ✅ 环境隔离，避免依赖冲突
- ✅ 支持水平扩展
- ✅ 开发和生产环境一致
- ✅ 易于备份和迁移

### 传统部署 (可选)

如果你需要传统的系统服务部署方式：

```bash
# 1. 安装系统依赖
sudo apt-get update
sudo apt-get install mysql-server redis-server nginx

# 2. 构建应用
cargo build --release

# 3. 创建服务目录
sudo mkdir -p /opt/group-packet
sudo cp target/release/group-packet /opt/group-packet/
sudo cp -r config /opt/group-packet/
sudo cp -r data /opt/group-packet/

# 4. 创建系统服务
sudo tee /etc/systemd/system/group-packet.service > /dev/null <<EOF
[Unit]
Description=Group Packet Service
After=network.target

[Service]
Type=simple
User=www-data
WorkingDirectory=/opt/group-packet
ExecStart=/opt/group-packet/group-packet
Restart=always
RestartSec=5

[Install]
WantedBy=multi-user.target
EOF

# 5. 启动服务
sudo systemctl daemon-reload
sudo systemctl enable group-packet
sudo systemctl start group-packet
```

**传统部署适用场景：**
- 需要直接访问系统资源
- 对容器化有特殊要求
- 需要与现有系统服务集成

## 📈 监控与日志

### 日志配置
```yaml
logger:
  enable: true
  level: info
  format: json
  log_dir: data/log
  file_name: app_log
```

### 监控指标
- 请求响应时间
- 数据库连接池状态
- Redis 缓存命中率
- 内存使用情况
- 错误率统计


## 📄 许可证

本项目采用 MIT 许可证 - 查看 [LICENSE](LICENSE) 文件了解详情。

## 🙏 致谢

感谢以下开源项目的支持：
- [Axum](https://github.com/tokio-rs/axum) - 异步 Web 框架
- [SeaORM](https://github.com/SeaQL/sea-orm) - 异步 ORM
- [Alloy](https://github.com/alloy-rs/alloy) - EVM 开发工具
- [Solana](https://github.com/solana-labs/solana) - Solana 区块链


**Group Packet** - 让拼团变得更简单、更安全、更高效！ 🚀
