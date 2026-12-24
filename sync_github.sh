#!/bin/bash
set -e

echo "🚀 Typwriter GitHub Senkronizasyonu..."

# 1. Tüm takip edilen ve yeni dosyaları ekle (.gitignore dikkate alınır)
git add -A

# 2. Temiz commit oluştur
git commit -m "chore: sync project updates" || echo "Değişiklik yok veya zaten commit edildi."

# 3. Ana dalı 'main' olarak adlandır
git branch -M main

# 4. Uzak depoyu bağla
git remote remove origin 2>/dev/null || true
git remote add origin https://github.com/mehmet552/typwriter.git

echo ""
echo "✅ Yerel git deposu hazırlandı."
echo "📤 GitHub'a push yapmak için:"
echo "   git push -u origin main"
