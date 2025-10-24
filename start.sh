#!/bin/bash

# Group Packet 快速启动脚本
# 使用 Docker Compose 一键部署整个应用栈

set -e

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}🚀 启动 Group Packet 服务...${NC}"

# 检查 Docker 和 Docker Compose 是否安装
if ! command -v docker &> /dev/null; then
    echo -e "${RED}❌ Docker 未安装，请先安装 Docker${NC}"
    exit 1
fi

if ! command -v docker-compose &> /dev/null; then
    echo -e "${RED}❌ Docker Compose 未安装，请先安装 Docker Compose${NC}"
    exit 1
fi

# 检查环境变量文件
if [ ! -f .env ]; then
    echo -e "${YELLOW}⚠️  未找到 .env 文件，创建默认配置...${NC}"
    cat > .env << EOF
# 数据库配置
MYSQL_ROOT_PASSWORD=password
MYSQL_USER=group_packet
MYSQL_PASSWORD=password

# Redis 配置
REDIS_URL=redis://redis:6379

# 应用配置
RUST_LOG=info
RUST_BACKTRACE=1
EOF
    echo -e "${GREEN}✅ 已创建 .env 文件${NC}"
fi

# 创建必要的目录
echo -e "${YELLOW}📁 创建必要的目录...${NC}"
mkdir -p data/log
mkdir -p data/static
mkdir -p data/upload

# 启动服务
echo -e "${YELLOW}🐳 启动 Docker 服务...${NC}"
docker-compose up -d

# 等待服务启动
echo -e "${YELLOW}⏳ 等待服务启动...${NC}"
sleep 10

# 检查服务状态
echo -e "${YELLOW}📊 检查服务状态...${NC}"
if docker-compose ps | grep -q "Up"; then
    echo -e "${GREEN}✅ 服务启动成功！${NC}"
    echo ""
    echo -e "${BLUE}📋 服务信息：${NC}"
    echo -e "  🌐 应用地址: http://localhost:7001"
    echo -e "  🌐 Nginx地址: http://localhost:80"
    echo -e "  🗄️  数据库: localhost:3306"
    echo -e "  🔴 Redis: localhost:6379"
    echo ""
    echo -e "${BLUE}🔧 管理命令：${NC}"
    echo -e "  查看状态: docker-compose ps"
    echo -e "  查看日志: docker-compose logs -f"
    echo -e "  停止服务: docker-compose down"
    echo -e "  重启服务: docker-compose restart"
    echo ""
    echo -e "${GREEN}🎉 部署完成！访问 http://localhost 开始使用${NC}"
else
    echo -e "${RED}❌ 服务启动失败！${NC}"
    echo -e "${YELLOW}📋 查看错误日志：${NC}"
    docker-compose logs
    exit 1
fi
