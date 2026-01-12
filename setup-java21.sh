#!/bin/bash
# 设置 Java 21 环境变量脚本

# 查找并设置 Java 21
JAVA_21_HOME=$(/usr/libexec/java_home -v 21 2>/dev/null)

if [ -z "$JAVA_21_HOME" ]; then
    # 如果找不到，尝试使用已知的路径
    if [ -d "/Library/Java/JavaVirtualMachines/liberica-jdk-21.jdk/Contents/Home" ]; then
        JAVA_21_HOME="/Library/Java/JavaVirtualMachines/liberica-jdk-21.jdk/Contents/Home"
    else
        echo "错误: 找不到 Java 21"
        echo "请安装 Java 21 或设置 JAVA_HOME 环境变量"
        exit 1
    fi
fi

export JAVA_HOME="$JAVA_21_HOME"
export PATH="$JAVA_HOME/bin:$PATH"

echo "✓ 已设置 JAVA_HOME = $JAVA_HOME"
echo "✓ Java 版本:"
$JAVA_HOME/bin/java -version

# 如果是在脚本中调用，执行后续命令
if [ "$1" != "" ]; then
    exec "$@"
fi
