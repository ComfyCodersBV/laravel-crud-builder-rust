<?php

declare(strict_types=1);

use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;
use Orchestra\Testbench\Foundation\Application;

require getcwd() . '/vendor/autoload.php';

$driver = $argv[1] ?? 'sqlite';
$outputFile = $argv[2] ?? __DIR__ . "/{$driver}.sql";

$connections = [
    'sqlite' => [
        'driver' => 'sqlite',
        'database' => ':memory:',
        'prefix' => '',
    ],
    'mysql' => [
        'driver' => 'mysql',
        'url' => getenv('FIXTURE_DATABASE_URL') ?: null,
        'charset' => 'utf8mb4',
        'collation' => 'utf8mb4_unicode_ci',
        'prefix' => '',
        'engine' => null,
    ],
    'postgres' => [
        'driver' => 'pgsql',
        'url' => getenv('FIXTURE_DATABASE_URL') ?: null,
        'charset' => 'utf8',
        'prefix' => '',
        'search_path' => 'public',
    ],
];

$app = Application::create(options: ['extra' => ['dont-discover' => ['*']]]);

$app['config']->set('database.default', 'fixture');
$app['config']->set('database.connections.fixture', $connections[$driver]);

$tables = [
    'authors' => function (Blueprint $table) {
        $table->id();
        $table->string('name');
        $table->string('email');
    },
    'categories' => function (Blueprint $table) {
        $table->id();
        $table->string('slug');
        $table->string('title');
    },
    'tags' => function (Blueprint $table) {
        $table->id();
        $table->string('slug');
        $table->string('label');
    },
    'reviewers' => function (Blueprint $table) {
        $table->id();
        $table->string('name');
    },
    'users' => function (Blueprint $table) {
        $table->id();
        $table->string('username');
        $table->string('email')->unique();
        $table->timestamp('email_verified_at')->nullable();
        $table->string('password');
        $table->rememberToken();
        $table->timestamps();
    },
    'articles' => function (Blueprint $table) {
        $table->id();
        $table->string('title');
        $table->string('slug')->nullable();
        $table->char('code', 8);
        $table->string('external_id');
        $table->text('body');
        $table->mediumText('summary');
        $table->longText('notes')->nullable();
        $table->tinyText('tagline')->nullable();
        $table->integer('views');
        $table->bigInteger('likes');
        $table->smallInteger('rank')->nullable();
        $table->mediumInteger('shares');
        $table->unsignedInteger('reads');
        $table->decimal('price', 8, 2);
        $table->float('rating');
        $table->double('score')->nullable();
        $table->boolean('published');
        $table->boolean('pinned')->nullable();
        $table->tinyInteger('priority');
        $table->string('is_featured');
        $table->integer('has_comments');
        $table->date('published_on');
        $table->dateTime('published_at')->nullable();
        $table->timestamp('reviewed_at')->nullable();
        $table->timestampTz('archived_at')->nullable();
        $table->time('starts_at');
        $table->timeTz('closes_at')->nullable();
        $table->year('edition')->nullable();
        $table->json('metadata')->nullable();
        $table->jsonb('settings')->nullable();
        $table->uuid('reference');
        $table->enum('status', ['draft', 'published']);
        $table->string('contact_email');
        $table->string('backup_email')->nullable();
        $table->string('api_password');
        $table->string('password');
        $table->rememberToken();
        $table->timestamp('email_verified_at')->nullable();
        $table->string('background_color');
        $table->string('accent_colour')->nullable();
        $table->integer('is_email_public');
        $table->foreignId('author_id');
        $table->foreignId('editor_id')->nullable();
        $table->unsignedInteger('category_id');
        $table->unsignedBigInteger('reviewer_id')->nullable();
        $table->integer('team_id');
        $table->smallInteger('tag_id');
        $table->mediumInteger('legacy_id')->nullable();
        $table->bigInteger('blog_post_id');
        $table->tinyInteger('flag_id');
        $table->year('release_year_id')->nullable();
        $table->string('name');
        $table->string('username')->nullable();
        $table->string('label');
        $table->timestamps();
        $table->softDeletes();
    },
];

$statements = DB::connection()->pretend(function () use ($tables) {
    foreach ($tables as $name => $definition) {
        Schema::create($name, $definition);
    }
});

$sql = '';

foreach (array_reverse(array_keys($tables)) as $name) {
    $sql .= "drop table if exists {$name};\n";
}

foreach ($statements as $statement) {
    $sql .= $statement['query'] . ";\n";
}

file_put_contents($outputFile, $sql);
