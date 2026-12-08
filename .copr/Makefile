# Copr builds the source package with this / Copr crea el paquete fuente con esto
outdir ?= $(CURDIR)
top := $(abspath $(dir $(lastword $(MAKEFILE_LIST)))/..)
version := $(shell sed -n 's/^version = "\(.*\)"/\1/p' $(top)/Cargo.toml | head -1)
name := HyprDesk-$(version)

srpm:
	dnf -y install rpm-build tar
	rm -rf /tmp/$(name) && mkdir -p /tmp/$(name)
	tar -C $(top) --exclude=.git --exclude=target --exclude=build --exclude=.buildcache -cf - . | tar -C /tmp/$(name) -xf -
	tar -C /tmp -czf $(outdir)/$(name).tar.gz $(name)
	sed 's/^Version:.*/Version:        $(version)/' $(top)/pkg/hyprdesk.spec > $(outdir)/hyprdesk.spec
	rpmbuild -bs --define '_sourcedir $(outdir)' --define '_srcrpmdir $(outdir)' $(outdir)/hyprdesk.spec
