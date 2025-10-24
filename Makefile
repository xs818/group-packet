
.PHONY: help install generate migrate build run dev clean test

ifneq (,$(wildcard ./.env))
    include .env
    export
endif

# 默认目标
.DEFAULT_GOAL := help

# 颜色定义
BLUE := \033[0;34m
GREEN := \033[0;32m
YELLOW := \033[1;33m
RED := \033[0;31m
NC := \033[0m # No Color


# 帮助信息
help: ## 显示帮助信息
	@echo "$(BLUE)DEX Aggregator 开发命令$(NC)"
	@echo ""
	@echo "$(YELLOW)可用命令:$(NC)"
	@awk 'BEGIN {FS = ":.*?## "} /^[a-zA-Z_-]+:.*?## / {printf "  $(GREEN)%-15s$(NC) %s\n", $$1, $$2}' $(MAKEFILE_LIST)


# 安装依赖
install: ## 安装必要的工具
	@echo "$(BLUE)[INFO]$(NC) 安装 sea-orm-cli..."
	cargo install sea-orm-cli
	@echo "$(GREEN)[SUCCESS]$(NC) 安装完成"

# 生成 entity
generate: ## 从数据库生成 entity 文件
	@echo "$(BLUE)[INFO]$(NC) 生成 entity 文件..."
	@if ! command -v sea-orm-cli >/dev/null 2>&1; then \
		echo "$(RED)[ERROR]$(NC) sea-orm-cli 未安装，请运行 'make install'"; \
		exit 1; \
	fi
	sea-orm-cli generate entity \
		-u $(DATABASE_URL) \
		-o ./src/entity \
		--with-serde both \
		--with-copy-enums \
		--date-time-crate chrono \
		--serde-skip-deserializing-primary-key
	@echo "$(GREEN)[SUCCESS]$(NC) Entity 文件生成完成"

# 运行迁移
migrate: ## 运行数据库迁移
	@echo "$(BLUE)[INFO]$(NC) 运行数据库迁移..."
	cd migration && cargo run up
	@echo "$(GREEN)[SUCCESS]$(NC) 数据库迁移完成"