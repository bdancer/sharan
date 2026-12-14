# make ARCH=aarch64|i486 [KIND=release|test|sanitize]: runs inside the image of Dockerfile, see check.py
ARCH ?= aarch64
KIND ?= release
LIB_aarch64 = lib64
LIB_i486 = lib
OUT = build/$(ARCH)-$(KIND)
SDK = /sdk/$(ARCH)
LIB = $(SDK)/usr/$(LIB_$(ARCH))
CXX = /opt/cross/bin/$(ARCH)-meego-linux-gnu-g++ -B/opt/cross/bin/$(ARCH)-meego-linux-gnu- --sysroot=$(SDK)
# the SDK's own moc is a program of the phone's kind, and runs here with the phone's libraries
MOC = /sdk/i486/lib/ld-linux.so.2 --library-path /sdk/i486/usr/lib:/sdk/i486/lib /sdk/i486/usr/lib/qt5/bin/moc

QT = Core Gui Qml Quick DBus Compositor
FOREIGN = $(QT:%=-isystem $(SDK)/usr/include/qt5/Qt%) -isystem $(SDK)/usr/include/qt5 -isystem $(SDK)/usr/include/mlite5 \
	-isystem /opt/fmt/include -isystem /opt/lipstick/src -isystem /opt/lipstick/src/compositor -isystem /opt/lipstick/src/notifications -isystem /opt/lipstick/src/touchscreen -isystem /opt/lipstick/src/devicestate -isystem /opt/lipstick/src/screenlock -isystem /opt/lipstick/src/components
DEFINES = -DQT_NO_CAST_TO_ASCII -DQT_NO_FOREACH -DQT_COMPOSITOR_QUICK -DQT_WAYLAND_COMPOSITOR_QUICK -DFMT_HEADER_ONLY
CXXFLAGS = -std=c++20 -fPIC -O2 -g -Wall -Wextra -Wshadow -Werror -fstack-protector-strong -D_FORTIFY_SOURCE=2 -Isrc -I$(OUT) $(DEFINES)
LDFLAGS = -pie -rdynamic -Wl,--as-needed,-z,relro,-z,now -Wl,-rpath-link,$(LIB) -Wl,-rpath-link,$(SDK)/$(LIB_$(ARCH))
LIBS = -L$(LIB) $(QT:%=-lQt5%) -lmlite5 -l:liblipstick-qt5.so.0 -lGLESv2

NAMES = main guard switch edges phone pictures questions
MOCS = edges phone questions
ifneq ($(KIND),release)
NAMES += test
MOCS += test
DEFINES += -DHOME_TEST -DQT_QML_DEBUG
FOREIGN += $(shell ls -d $(SDK)/usr/include/qt5/QtGui/5.*/QtGui $(SDK)/usr/include/qt5/QtGui/5.* | sed 's/^/-isystem /')
endif
ifeq ($(KIND),sanitize)
CXXFLAGS := $(filter-out -D_FORTIFY_SOURCE=2 -O2,$(CXXFLAGS)) -O1 -fsanitize=address,undefined -fno-omit-frame-pointer
LDFLAGS += -L/opt/cross/lib
endif
OBJECTS = $(NAMES:%=$(OUT)/%.o) $(MOCS:%=$(OUT)/moc_%.o)

export PATH := /opt/cross/bin:$(PATH)
.DEFAULT_GOAL = all
MAKEFLAGS += --no-print-directory
all: $(OUT)/bin/sharan-home $(if $(filter release,$(KIND)),,$(OUT)/bin/client $(OUT)/bin/stand-in)

$(OUT)/bin/sharan-home: $(OBJECTS) | $(OUT)/bin
	$(CXX) $(CXXFLAGS) $(LDFLAGS) -o $@ $^ $(LIBS)
$(OUT)/bin/client: test/client.cpp | $(OUT)/bin
	$(CXX) $(filter-out -fsanitize%,$(CXXFLAGS)) $(FOREIGN) $(filter-out -fsanitize%,$(LDFLAGS)) -o $@ $< $(LIBS)
$(OUT)/stand_in.moc: test/stand_in.cpp | $(OUT)
	$(MOC) $(DEFINES) -Isrc $< -o $@
$(OUT)/bin/stand-in: test/stand_in.cpp src/switch.cpp src/guard.cpp $(OUT)/stand_in.moc | $(OUT)/bin
	$(CXX) $(filter-out -fsanitize%,$(CXXFLAGS)) $(FOREIGN) $(filter-out -fsanitize%,$(LDFLAGS)) -o $@ test/stand_in.cpp src/switch.cpp src/guard.cpp $(LIBS)
$(OUT)/%.o: src/%.cpp $(wildcard src/*.h) | $(OUT)
	$(CXX) $(CXXFLAGS) $(FOREIGN) -c -o $@ $<
$(OUT)/moc_%.o: $(OUT)/moc_%.cpp
	$(CXX) $(CXXFLAGS) -Wno-shadow $(FOREIGN) -c -o $@ $<
$(OUT)/moc_%.cpp: src/%.h | $(OUT)
	$(MOC) $(DEFINES) -Isrc $< -o $@
$(OUT) $(OUT)/bin:
	mkdir -p $@

# for clang-tidy and clazy: what this project's files are compiled with
flags:
	@echo $(filter-out -Werror,$(CXXFLAGS)) $(FOREIGN)

.PHONY: all flags
.SECONDARY:
