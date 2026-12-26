#!/bin/bash
set -e

echo "📦 RPM paketleme hazırlanıyor..."

VERSION="${TYPWRITER_VERSION:-$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)}"

TOPDIR="$(pwd)/rpmbuild"
mkdir -p "$TOPDIR"/{BUILD,RPMS,SOURCES,SPECS,SRPMS}

# Kodları bir araya getirip tarball yap
tar -czf "$TOPDIR/SOURCES/typwriter-${VERSION}.tar.gz" \
    --exclude-vcs \
    --exclude="target" \
    --exclude="rpmbuild" \
    --exclude="dist" \
    --transform "s,^,typwriter-${VERSION}/," \
    .

# Spec dosyasını kopyala
cp rpm/typwriter.spec "$TOPDIR/SPECS/"

# RPM'i derle
rpmbuild --define "_topdir $TOPDIR" --define "_tmppath /tmp" --define "_typwriter_version $VERSION" -ba "$TOPDIR/SPECS/typwriter.spec"

mkdir -p dist
cp -v "$TOPDIR"/RPMS/*/typwriter-${VERSION}-1*.rpm dist/
rm -rf "$TOPDIR"

echo "✅ RPM başarıyla oluşturuldu ve dist/ dizinine kopyalandı!"
echo "📍 Konum: dist/typwriter-${VERSION}-1*.rpm"
