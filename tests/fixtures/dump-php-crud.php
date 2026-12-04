<?php

declare(strict_types=1);

use Illuminate\Console\OutputStyle;
use Illuminate\Console\View\Components\Factory;
use Illuminate\Filesystem\Filesystem;
use Illuminate\Support\Str;
use Orchestra\Testbench\Foundation\Application;
use Symfony\Component\Console\Input\ArrayInput;
use Symfony\Component\Console\Output\BufferedOutput;
use TranquilTools\CrudBuilder\Commands\CrudMakeCommand;

require getcwd() . '/vendor/autoload.php';

$fixtures = __DIR__;
$outputFile = $argv[1] ?? "{$fixtures}/php-crud.json";
$package = getcwd() . '/vendor/tranquil-tools/laravel-vue-crud-builder';
$resources = json_decode(file_get_contents("{$fixtures}/resources.json"), true);

$app = Application::create(options: ['extra' => ['dont-discover' => ['*']]]);

$sandbox = sys_get_temp_dir() . '/crud-builder-pages-' . uniqid();
$filesystem = new Filesystem;

$filesystem->ensureDirectoryExists("{$sandbox}/resources/js/pages");
$app->setBasePath($sandbox);

$command = new CrudMakeCommand($filesystem);
$command->setLaravel($app);

$reflection = new ReflectionObject($command);

$components = $reflection->getProperty('components');
$components->setValue($command, new Factory(new OutputStyle(new ArrayInput([]), new BufferedOutput)));

$style = $reflection->getProperty('pageStyle');
$style->setValue($command, 'per-resource');

$input = $reflection->getProperty('input');

$call = function (string $method, array $arguments = []) use ($command) {
    return (new ReflectionMethod($command, $method))->invokeArgs($command, $arguments);
};

$naming = [];
$pages = [];

foreach ($resources as $name) {
    $input->setValue($command, new ArrayInput(['name' => $name], $command->getDefinition()));

    $resource = $call('resourceName');

    $naming[$name] = [
        'resource' => $resource,
        'route_prefix' => Str::kebab(Str::plural($resource)),
        'index_page' => $call('pagePathFor', ['Index']),
        'title' => Str::headline(Str::plural($resource)),
        'singular_title' => Str::headline($resource),
    ];

    $directory = "{$sandbox}/resources/js/pages/" . Str::studly(Str::plural($resource));

    $filesystem->deleteDirectory($directory);

    $call('generateVuePages');

    foreach (['Index', 'Show', 'Form'] as $page) {
        $pages[$name][$page] = file_get_contents("{$directory}/{$page}.vue");
    }
}

$filesystem->deleteDirectory($sandbox);

$app['translator']->addNamespace('vue-crud-builder', "{$package}/lang");

preg_match_all(
    "/function (\\w+)\\(|__\\('vue-crud-builder::crud\\.(\\w+)', \\['name' => '\\{\\{ singularTitle \\}\\}'\\]\\)/",
    file_get_contents("{$package}/stubs/crud-controller.stub"),
    $matches,
    PREG_SET_ORDER,
);

$handler = null;
$translatedLines = [];

foreach ($matches as $match) {
    if ($match[1] !== '') {
        $handler = $match[1];

        continue;
    }

    $translatedLines[] = [$handler, $match[2]];
}

$messages = [];

foreach ($resources as $name) {
    foreach (['en', 'nl'] as $locale) {
        foreach ($translatedLines as [$handler, $key]) {
            $messages[$name][$locale][] = [
                'handler' => $handler,
                'key' => $key,
                'line' => __("vue-crud-builder::crud.{$key}", ['name' => $naming[$name]['singular_title']], $locale),
            ];
        }
    }
}

file_put_contents($outputFile, json_encode([
    'naming' => $naming,
    'pages' => $pages,
    'messages' => $messages,
    'translations' => [
        'en' => require "{$package}/lang/en/crud.php",
        'nl' => require "{$package}/lang/nl/crud.php",
    ],
], JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE) . "\n");
