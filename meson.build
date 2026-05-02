project(
  'math',
  version: '0.1.0',
  license: 'GPL-3.0-or-later',
  meson_version: '>= 1.0',
)

i18n = import('i18n')
gnome = import('gnome')

app_id = 'org.aether.Math'
bindir = get_option('prefix') / get_option('bindir')
datadir = get_option('prefix') / get_option('datadir')

subdir('po')

i18n.merge_file(
  input: 'data' / (app_id + '.desktop.in'),
  output: app_id + '.desktop',
  type: 'desktop',
  po_dir: 'po',
  install: true,
  install_dir: datadir / 'applications',
)

i18n.merge_file(
  input: 'data' / (app_id + '.appdata.xml.in'),
  output: app_id + '.appdata.xml',
  type: 'xml',
  po_dir: 'po',
  install: true,
  install_dir: datadir / 'metainfo',
)

install_data(
  'data' / (app_id + '.svg'),
  install_dir: datadir / 'icons' / 'hicolor' / 'scalable' / 'apps',
)

cargo_profile = get_option('buildtype') == 'release' ? 'release' : 'debug'

custom_target(
  'math',
  build_by_default: true,
  build_always_stale: true,
  output: app_id,
  console: true,
  command: [
    find_program('build-aux/build.sh'),
    meson.project_source_root() / 'Cargo.toml',
    meson.project_build_root() / 'cargo-target',
    '@OUTPUT0@',
    cargo_profile,
  ],
  install: true,
  install_dir: bindir,
)

gnome.post_install(
  gtk_update_icon_cache: true,
  update_desktop_database: true,
)
