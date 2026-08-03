subdir('icons')

blueprint_files = [
    'ui/window.blp',
    'ui/widgets/models/property_row.blp',
    'ui/widgets/selectors/reader_selector.blp',
    'ui/widgets/containers/session_information.blp',
]

blueprints = custom_target(
    input: files(blueprint_files),
    output: '.',
    command: [
        find_program('blueprint-compiler'),
        'batch-compile',
        '@OUTPUT@',
        '@CURRENT_SOURCE_DIR@',
        '@INPUT@',
    ],
)

resources = gnome.compile_resources(
    'lyra',
    'lyra.gresource.xml',
    dependencies: blueprints,
    gresource_bundle: true,
    source_dir: meson.current_build_dir(),
    install: true,
    install_dir: pkgdatadir,
)

settings_path = '/@0@/'.format(application_id.replace('.', '/'))
gschema_file = configure_file(
    input: 'dev.clozer.Lyra.gschema.xml.in',
    output: '@0@.gschema.xml'.format(application_id),
    configuration: {
        'app_id': application_id,
        'settings_path': settings_path,
    },
)

install_data(gschema_file, install_dir: datadir / 'glib-2.0' / 'schemas')

desktop_file = configure_file(
    input: 'lyra.desktop.in',
    output: '@0@.desktop'.format(application_id),
    configuration: {'app_id': application_id},
    install_dir: join_paths(get_option('datadir'), 'applications'),
)
desktop_utils = find_program('desktop-file-validate', required: true)
test('Validate desktop file', desktop_utils, args: [desktop_file])
