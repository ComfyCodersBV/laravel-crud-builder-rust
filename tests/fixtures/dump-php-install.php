<?php

declare(strict_types=1);

use Illuminate\Filesystem\Filesystem;
use Orchestra\Testbench\Foundation\Application;
use TranquilTools\CrudBuilder\Commands\InstallCommand;

require getcwd() . '/vendor/autoload.php';

$fixtures = __DIR__;
$outputFile = $argv[1] ?? "{$fixtures}/php-install.json";
$cases = json_decode(file_get_contents("{$fixtures}/install-cases.json"), true);

$app = Application::create(options: ['extra' => ['dont-discover' => ['*']]]);
$filesystem = new Filesystem;

$recorder = new class
{
    public array $messages = [];

    public function info(string $text): void
    {
        $this->messages[] = ['level' => 'info', 'text' => $text];
    }

    public function warn(string $text): void
    {
        $this->messages[] = ['level' => 'warning', 'text' => $text];
    }
};

$command = new InstallCommand;
$command->setLaravel($app);

$reflection = new ReflectionObject($command);
$reflection->getProperty('components')->setValue($command, $recorder);

$property = fn (string $name) => $reflection->getProperty($name)->getValue($command);

$call = function (string $method, array $arguments = []) use ($command) {
    return (new ReflectionMethod($command, $method))->invokeArgs($command, $arguments);
};

$results = [];

foreach ($cases as $name => $files) {
    $sandbox = sys_get_temp_dir() . '/crud-builder-install-' . uniqid();

    $filesystem->ensureDirectoryExists($sandbox);
    $app->setBasePath($sandbox);

    foreach ($files as $file => $contents) {
        $filesystem->ensureDirectoryExists(dirname("{$sandbox}/{$file}"));
        file_put_contents("{$sandbox}/{$file}", $contents);
    }

    $recorder->messages = [];

    $call('installAliases', [$property('viteAliases')]);
    $call('installTsPaths', [$property('tsConfigPaths')]);
    $call('updateAppCss');
    $call('reportInertiaLayout');

    $results[$name] = [
        'messages' => $recorder->messages,
        'files' => (object) array_map(
            fn (string $file): string => file_get_contents("{$sandbox}/{$file}"),
            array_combine(array_keys($files), array_keys($files)),
        ),
    ];

    $filesystem->deleteDirectory($sandbox);
}

file_put_contents($outputFile, json_encode([
    'aliases' => $property('viteAliases'),
    'ts_paths' => $property('tsConfigPaths'),
    'vendor_sources' => $property('vendorSources'),
    'cases' => $results,
], JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE) . "\n");
