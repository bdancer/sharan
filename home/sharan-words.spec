# The word lists of Sharan's keyboard, in a package of their own: most of Sharan's size, and they seldom change, so an update of
# Sharan does not bring them again. Their version is keyboard/words/VERSION, raised by hand when the lists change. Filled in by
# test/inside.py package. The keyboard works without them, with no words to offer.
%global debug_package %{nil}
%global __os_install_post %{nil}
%global _build_id_links none
%global _binary_payload w6.xzdio
%global _buildhost localhost
AutoReqProv: no

Name:       sharan-words
Summary:    Word lists for the suggestions of Sharan's keyboard on Sailfish OS
Version:    @VERSION@
Release:    %{?rel}%{!?rel:0.home}
# the same files on every phone
BuildArch:  noarch
License:    Apache-2.0 AND CC0-1.0
URL:        https://sailfish.bnblab.io/
Vendor:     Sharan
Packager:   Sharan (https://github.com/bdancer/sharan/issues)

%description
The words that Sharan's keyboard offers and corrects as you type, for each language that has a list, and what often comes
after a word. From the Android keyboard (AOSP LatinIME, Apache-2.0) and from the sentences of Common Voice (CC0).
Sharan's updates install it first. Without it the keyboard types as before, with no words to offer.

%install
cp -a /tmp/package/words/. %{buildroot}/

%files
%defattr(-,root,root,-)
# the folders too, so that the package leaves none behind, also after Sharan is gone
%dir /usr/share/sharan-home
%dir /usr/share/sharan-home/keyboard
%dir /usr/share/sharan-home/keyboard/words
/usr/share/sharan-home/keyboard/words/*.json
/usr/share/licenses/sharan-words
