<?php

declare(strict_types=1);

use Illuminate\Filesystem\Filesystem;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Str;
use Orchestra\Testbench\Foundation\Application;
use TranquilTools\CrudBuilder\Commands\CrudMakeCommand;

require getcwd() . '/vendor/autoload.php';
require __DIR__ . '/php-models.php';

$fixtures = __DIR__;
$databaseUrl = getenv('TEST_DATABASE_URL') ?: '';
$driver = match (true) {
    str_starts_with($databaseUrl, 'mysql') => 'mysql',
    str_starts_with($databaseUrl, 'postgres') => 'postgres',
    default => 'sqlite',
};
$outputFile = $argv[1] ?? "{$fixtures}/php-schema-{$driver}.json";

$connection = match ($driver) {
    'mysql' => [
        'driver' => 'mysql',
        'url' => $databaseUrl,
        'charset' => 'utf8mb4',
        'collation' => 'utf8mb4_unicode_ci',
        'prefix' => '',
    ],
    'postgres' => [
        'driver' => 'pgsql',
        'url' => preg_replace('/^postgres(ql)?:/', 'pgsql:', $databaseUrl),
        'charset' => 'utf8',
        'prefix' => '',
        'search_path' => 'public',
    ],
    default => [
        'driver' => 'sqlite',
        'database' => ':memory:',
        'prefix' => '',
    ],
};

$app = Application::create(options: ['extra' => ['dont-discover' => ['*']]]);

$app['config']->set('database.default', 'fixture');
$app['config']->set('database.connections.fixture', $connection);

$statements = array_filter(array_map('trim', explode(";\n", file_get_contents("{$fixtures}/schema/{$driver}.sql"))));

foreach ($statements as $statement) {
    DB::unprepared($statement);
}

$command = new CrudMakeCommand(new Filesystem);
$command->setLaravel($app);

$call = function (string $method, array $arguments) use ($command) {
    $reflection = new ReflectionMethod($command, $method);

    return $reflection->invokeArgs($command, $arguments);
};

$parseFields = function (string $fields): array {
    $parsed = [];

    foreach (array_filter(explode("\n\n", $fields), fn (string $block) => trim($block) !== '') as $block) {
        $matched = preg_match(
            "/^\s*(\w+)::make\('([^']*)'\)\n\s*->label\('([^']*)'\)(?:\n\s*->options\((.*?)\))?(?:\n\s*->(required|nullable)\(\))?,(?: \/\/ TODO: add (\w+) options)?$/s",
            $block,
            $matches,
        );

        if ($matched !== 1) {
            throw new RuntimeException("Unexpected field line: {$block}");
        }

        $field = [
            'kind' => $matches[1],
            'label' => $matches[3],
            'required' => ($matches[5] ?? '') === 'required',
            'nullable' => ($matches[5] ?? '') === 'nullable',
        ];

        if ($matches[1] === 'Select') {
            $options = $matches[4];
            $model = preg_match("/^\\\\App\\\\Models\\\\(\w+)::query\(\)->pluck\('([^']*)', 'id'\)->toArray\(\)$/", $options, $optionMatches) === 1;
            $todo = $options === '[]' && ($matches[6] ?? '') !== '';
            $todoMatches = [1 => $matches[6] ?? null];

            if (! $model && ! $todo) {
                throw new RuntimeException("Unexpected options: {$options}");
            }

            $field['relation'] = $model ? $optionMatches[1] : $todoMatches[1];
            $field['label_column'] = $model ? $optionMatches[2] : null;
        }

        $parsed[$matches[2]] = $field;
    }

    return $parsed;
};

$parseColumns = function (string $columns): array {
    $parsed = [];
    $search = [];

    foreach (array_filter(explode("\n", $columns)) as $line) {
        if (preg_match("/^\s*->withGlobalSearch\(columns: \[(.*)\]\)$/", $line, $matches) === 1) {
            $search = array_map(fn (string $column) => trim($column, "'"), explode(', ', $matches[1]));

            continue;
        }

        if (preg_match("/^\s*->column\('([^']*)', '([^']*)'(, sortable: true)?\)$/", $line, $matches) !== 1) {
            throw new RuntimeException("Unexpected column line: {$line}");
        }

        $parsed[$matches[1]] = [
            'label' => $matches[2],
            'sortable' => ($matches[3] ?? '') !== '',
        ];
    }

    return [$parsed, $search];
};

$tables = [];

foreach (['articles' => 'App\\Models\\Article', 'users' => 'App\\Models\\User'] as $table => $model) {
    [, $fields] = $call('schemaToFormContent', [$model, []]);
    [, , , $columnLines] = $call('schemaToTableContent', [$model, []]);

    $fields = $parseFields($fields);
    [$tableColumns, $search] = $parseColumns($columnLines);

    $columns = [];

    foreach (DB::getSchemaBuilder()->getColumns($table) as $column) {
        $columns[] = [
            'name' => $column['name'],
            'type_name' => $column['type_name'],
            'nullable' => (bool) $column['nullable'],
            'field' => $fields[$column['name']] ?? null,
            'table_column' => $tableColumns[$column['name']] ?? null,
        ];
    }

    $tables[$table] = [
        'columns' => $columns,
        'search_columns' => $search,
    ];
}

$naming = json_decode(file_get_contents("{$fixtures}/naming.json"), true);

file_put_contents($outputFile, json_encode([
    'tables' => $tables,
    'headline' => array_combine($naming, array_map(fn (string $value) => Str::headline($value), $naming)),
    'studly' => array_combine($naming, array_map(fn (string $value) => Str::studly($value), $naming)),
], JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE) . "\n");
