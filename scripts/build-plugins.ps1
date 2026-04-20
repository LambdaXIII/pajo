#!/usr/bin/env pwsh

# Pajo 插件构建后处理脚本
# 在主程序构建后运行，将插件复制到预期位置

$ErrorActionPreference = "Stop"

$ProjectRoot = Split-Path -Parent $PSScriptRoot
$TargetDir = Join-Path $ProjectRoot "target\debug"
$PluginsDir = Join-Path $TargetDir "plugins"

Write-Host "Pajo 插件构建后处理" -ForegroundColor Cyan

if (-not (Test-Path $PluginsDir)) {
    New-Item -ItemType Directory -Path $PluginsDir -Force | Out-Null
    Write-Host "创建插件目录: $PluginsDir" -ForegroundColor Green
}

$Plugins = @(
    @{
        Name = "pajo_markdown"
        Package = "pajo-markdown"
    }
)

foreach ($plugin in $Plugins) {
    $dllName = "$($plugin.Name).dll"
    $dllPath = Join-Path $TargetDir $dllName

    if (Test-Path $dllPath) {
        $destPath = Join-Path $PluginsDir $dllName
        Copy-Item -Path $dllPath -Destination $destPath -Force
        Write-Host "已复制插件: $($plugin.Name)" -ForegroundColor Green
    } else {
        Write-Host "警告: 未找到 $($plugin.Name) (期望位置: $dllPath)" -ForegroundColor Yellow
    }
}

Write-Host "插件组装完成" -ForegroundColor Cyan