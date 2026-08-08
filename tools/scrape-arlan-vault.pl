#!/usr/bin/env perl
use strict;
use warnings;
use utf8;

use Digest::SHA qw(sha256_hex);
use Encode qw(decode encode);
use File::Basename qw(dirname);
use File::Path qw(make_path remove_tree);
use File::Spec;
use FindBin;
use Getopt::Long qw(GetOptions);
use JSON::PP;
use POSIX qw(strftime);

my $base_url = 'https://arlan.me';
my $output = File::Spec->catdir($FindBin::Bin, '..', 'references', 'arlan-vault');
my $help = 0;
GetOptions(
    'base-url=s' => \$base_url,
    'output=s'   => \$output,
    'help'       => \$help,
) or usage();
usage() if $help;

$base_url =~ s{/+$}{};
$output = File::Spec->rel2abs($output);

my $json = JSON::PP->new->utf8->canonical->pretty;
my $fetched_at = strftime('%Y-%m-%dT%H:%M:%SZ', gmtime);

my $robots = fetch_url("$base_url/robots.txt");
die "arlan.me robots.txt disallows /vault\n"
    if $robots =~ /^Disallow:\s*\/vault\b/im;
my $sitemap = fetch_url("$base_url/sitemap.xml");
my @detail_urls = grep { m{^\Q$base_url\E/vault/[^/]+$} }
    map { decode_entities($_) } ($sitemap =~ m{<loc>(.*?)</loc>}g);

my $index_url = "$base_url/vault";
my $index_html = fetch_url($index_url);
my $index_records = parse_flight_records($index_html, $index_url);
my $collection = find_hash(
    [values %$index_records],
    sub { exists $_[0]->{entries} && exists $_[0]->{prompts} },
);
die "could not find Vault entries and prompts in $index_url\n" if !$collection;

my %entries = map { $_->{slug} => { %$_ } }
    grep { ref($_) eq 'HASH' && defined $_->{slug} } @{$collection->{entries}};
my $prompt_refs = $collection->{prompts};

my $staging = "$output.tmp.$$";
remove_tree($staging) if -e $staging;
make_path(File::Spec->catdir($staging, 'entries'));

my @manifest_entries;
for my $slug (sort keys %entries) {
    my $entry = $entries{$slug};
    my $entry_dir = File::Spec->catdir($staging, 'entries', $slug);
    make_path($entry_dir);

    my $prompt_ref = $prompt_refs->{$slug};
    if (defined $prompt_ref) {
        my $prompt = referenced_text($index_records, $prompt_ref, "prompt for $slug");
        write_utf8(File::Spec->catfile($entry_dir, 'prompt.md'), $prompt);
        my $files = extract_markdown_files($prompt);
        write_source_files($entry_dir, $files) if @$files;
        $entry->{extracted_source_files} = [map { $_->{path} } @$files];
    }

    $entry->{source_url} = "$base_url/vault/$slug";
    $entry->{source_url} = $index_url if $entry->{kind} && $entry->{kind} eq 'canvas';
    push @manifest_entries, $entry;
}

for my $url (@detail_urls) {
    my ($slug) = $url =~ m{/([^/]+)$};
    die "detail route $url has no matching index entry\n" if !exists $entries{$slug};
    my $entry_dir = File::Spec->catdir($staging, 'entries', $slug);
    my $html = fetch_url($url);
    my $records = parse_flight_records($html, $url);

    my $files_node = find_hash(
        [values %$records],
        sub { ref($_[0]->{files}) eq 'ARRAY' },
    );
    die "could not find source files in $url\n" if !$files_node;

    my @files;
    for my $file (@{$files_node->{files}}) {
        next if ref($file) ne 'HASH';
        my $path = safe_source_path($file->{file});
        my $code = referenced_text($records, $file->{code}, "$url source $path");
        push @files, { path => $path, code => $code };
    }
    write_source_files($entry_dir, \@files);

    my $prompt_ref = find_scalar_for_key(
        [values %$records],
        'label', 'Copy prompt', 'text',
    );
    if ($prompt_ref) {
        my $prompt = referenced_text($records, $prompt_ref, "prompt for $slug");
        write_utf8(File::Spec->catfile($entry_dir, 'prompt.md'), $prompt);
    }

    my $markdown_ref = find_first_key([values %$records], 'markdown');
    if ($markdown_ref) {
        my $markdown = referenced_text($records, $markdown_ref, "markdown for $slug");
        write_utf8(File::Spec->catfile($entry_dir, 'upstream.md'), $markdown);
    }

    for my $manifest_entry (@manifest_entries) {
        next if $manifest_entry->{slug} ne $slug;
        $manifest_entry->{source_url} = $url;
        $manifest_entry->{extracted_source_files} = [map { $_->{path} } @files];
        last;
    }
}

my @asset_urls = discover_asset_urls(
    $base_url,
    $index_html,
    map {
        my $dir = File::Spec->catdir($staging, 'entries', $_->{slug});
        map { slurp_utf8($_) } grep { -f $_ }
            glob(File::Spec->catfile($dir, '*.md')),
            glob(File::Spec->catfile($dir, 'source', '*'));
    } @manifest_entries,
);

my $manifest = {
    schema_version => 1,
    source         => $index_url,
    fetched_at     => $fetched_at,
    license        => 'MIT (as stated by upstream)',
    entry_count    => scalar(@manifest_entries),
    detail_count   => scalar(@detail_urls),
    entries        => \@manifest_entries,
    referenced_assets_not_vendored => \@asset_urls,
};
write_bytes(File::Spec->catfile($staging, 'manifest.json'), $json->encode($manifest));
write_utf8(File::Spec->catfile($staging, 'README.md'), snapshot_readme($manifest));
write_utf8(File::Spec->catfile($staging, 'LICENSE'), mit_license());
write_utf8(File::Spec->catfile($staging, 'CHECKSUMS.sha256'), checksums($staging));

remove_tree($output) if -e $output;
rename($staging, $output) or die "rename $staging to $output: $!\n";
print "Extracted ", scalar(@manifest_entries), " Vault entries to $output\n";

sub usage {
    print <<'USAGE';
Usage: tools/scrape-arlan-vault.pl [--output PATH] [--base-url URL]

Extract the public, MIT-labelled source and prompts from arlan.me/vault's
Next.js Flight payload. Referenced binary/media assets are inventoried but
are not downloaded.
USAGE
    exit($help ? 0 : 2);
}

sub fetch_url {
    my ($url) = @_;
    print STDERR "fetch $url\n";
    open my $fh, '-|', 'curl', '--fail', '--location', '--silent', '--show-error',
        '--max-time', '60', '--user-agent', 'rats-reference-extractor/1.0', $url
        or die "could not run curl: $!\n";
    local $/;
    my $body = <$fh>;
    close $fh or die "curl failed for $url\n";
    return defined($body) ? $body : '';
}

sub parse_flight_records {
    my ($html, $url) = @_;
    my $stream = '';
    while ($html =~ m{self\.__next_f\.push\((\[.*?\])\)</script>}sg) {
        my $frame = eval { JSON::PP->new->utf8->decode($1) };
        die "invalid Next.js Flight frame in $url: $@\n" if $@;
        next if ref($frame) ne 'ARRAY' || @$frame < 2 || !defined $frame->[1];
        # Flight's T lengths are UTF-8 byte lengths, while JSON::PP returns
        # decoded character strings.
        $stream .= encode('UTF-8', $frame->[1]);
    }
    die "no Next.js Flight stream found in $url\n" if $stream eq '';

    my %records;
    my $position = 0;
    my $length = length($stream);
    while ($position < $length) {
        if (substr($stream, $position) =~ /\A([0-9a-f]+):T([0-9a-f]+),/) {
            my ($id, $hex_length) = ($1, $2);
            my $header_length = length($&);
            my $text_length = hex($hex_length);
            my $start = $position + $header_length;
            die "truncated text record $id in $url\n"
                if $start + $text_length > $length;
            my $bytes = substr($stream, $start, $text_length);
            $records{$id} = decode('UTF-8', $bytes, 1);
            $position = $start + $text_length;
            next;
        }

        my $newline = index($stream, "\n", $position);
        $newline = $length if $newline < 0;
        my $line = substr($stream, $position, $newline - $position);
        if ($line =~ /\A([0-9a-f]+):(.*)\z/s) {
            my ($id, $value) = ($1, $2);
            my $decoded = eval { JSON::PP->new->utf8->decode($value) };
            $records{$id} = $@ ? $value : $decoded;
        }
        $position = $newline + 1;
    }
    return \%records;
}

sub find_hash {
    my ($root, $predicate) = @_;
    my @queue = ref($root) eq 'ARRAY' ? @$root : ($root);
    while (@queue) {
        my $node = shift @queue;
        if (ref($node) eq 'HASH') {
            return $node if $predicate->($node);
            push @queue, values %$node;
        } elsif (ref($node) eq 'ARRAY') {
            push @queue, @$node;
        }
    }
    return;
}

sub find_first_key {
    my ($root, $wanted) = @_;
    my $node = find_hash($root, sub { exists $_[0]->{$wanted} });
    return $node ? $node->{$wanted} : undef;
}

sub find_scalar_for_key {
    my ($root, $match_key, $match_value, $result_key) = @_;
    my $node = find_hash($root, sub {
        defined($_[0]->{$match_key}) && !ref($_[0]->{$match_key})
            && $_[0]->{$match_key} eq $match_value
            && exists $_[0]->{$result_key};
    });
    return $node ? $node->{$result_key} : undef;
}

sub referenced_text {
    my ($records, $reference, $description) = @_;
    die "missing record reference for $description\n" if !defined $reference;
    return $reference if $reference !~ /^\$([0-9a-f]+)$/;
    my $record_id = $1;
    die "missing text record $record_id ($description)\n"
        if !exists $records->{$record_id} || ref($records->{$record_id});
    return $records->{$record_id};
}

sub extract_markdown_files {
    my ($markdown) = @_;
    my @files;
    my $block = 0;
    while ($markdown =~ /^###\s+(.+?)\s*\n```([^\n]*)\n(.*?)^```\s*$/msg) {
        my ($heading, $language, $code) = ($1, lc($2), $3);
        $heading =~ s/^`|`$//g;
        my $path;
        eval { $path = safe_source_path($heading) };
        if ($@ || $path !~ m{\.[A-Za-z0-9]+$}) {
            $block++;
            my %extension = (
                css => 'css', glsl => 'glsl', html => 'html', js => 'js',
                jsx => 'jsx', rust => 'rs', sh => 'sh', ts => 'ts', tsx => 'tsx',
            );
            my $extension = $extension{$language} || 'txt';
            $path = "_blocks/block-$block.$extension";
        }
        push @files, { path => $path, code => $code };
    }
    return \@files;
}

sub safe_source_path {
    my ($path) = @_;
    die "missing source path\n" if !defined $path;
    $path =~ s/^\s+|\s+$//g;
    $path =~ s{^\./}{};
    die "unsafe source path: $path\n"
        if $path eq '' || File::Spec->file_name_is_absolute($path)
            || $path =~ m{(?:^|/)\.\.(?:/|$)} || $path =~ /[\x00-\x1f]/;
    return $path;
}

sub write_source_files {
    my ($entry_dir, $files) = @_;
    my %seen;
    for my $file (@$files) {
        my $path = safe_source_path($file->{path});
        die "duplicate extracted source path $path\n" if $seen{$path}++;
        my $destination = File::Spec->catfile($entry_dir, 'source', split('/', $path));
        write_utf8($destination, $file->{code});
    }
}

sub discover_asset_urls {
    my ($base, @texts) = @_;
    my %urls;
    for my $text (@texts) {
        while ($text =~ m{(?:https?://[^/\s"')]+)?(/vault/[A-Za-z0-9_./?=&%+~-]+)}g) {
            my $path = $1;
            next if $path =~ m{^/vault/[A-Za-z0-9-]+/?$};
            $urls{"$base$path"} = 1;
        }
    }
    return sort keys %urls;
}

sub decode_entities {
    my ($text) = @_;
    $text =~ s/&amp;/&/g;
    $text =~ s/&lt;/</g;
    $text =~ s/&gt;/>/g;
    $text =~ s/&quot;/"/g;
    $text =~ s/&#39;/'/g;
    return $text;
}

sub write_utf8 {
    my ($path, $text) = @_;
    write_bytes($path, encode('UTF-8', $text));
}

sub write_bytes {
    my ($path, $bytes) = @_;
    make_path(dirname($path));
    open my $fh, '>:raw', $path or die "write $path: $!\n";
    print {$fh} $bytes;
    close $fh or die "close $path: $!\n";
}

sub slurp_utf8 {
    my ($path) = @_;
    open my $fh, '<:raw', $path or die "read $path: $!\n";
    local $/;
    my $bytes = <$fh>;
    close $fh;
    return decode('UTF-8', $bytes, 1);
}

sub snapshot_readme {
    my ($manifest) = @_;
    return <<"README";
# Arlan Vault reference snapshot

This directory is a source-reference extraction of [arlan.me/vault]($manifest->{source}),
fetched at `$manifest->{fetched_at}` before any Rats ports were written.

- Entries: $manifest->{entry_count}
- Detail pages with directly published source: $manifest->{detail_count}
- License stated by upstream: MIT (the site says “MIT → free to copy”)
- Author identified by upstream metadata: Arlan Marat

Each `entries/<slug>/` directory can contain:

- `prompt.md`: upstream's complete implementation prompt;
- `upstream.md`: upstream's detail-page article and code listing;
- `source/`: source files extracted without semantic changes.

The extractor splits fenced source blocks into files, but preserves every original prompt.
Media, fonts, Next.js bundles, and binary assets are **not vendored**. Their discovered URLs
are inventoried in `manifest.json`; some may have separate third-party rights.

Regenerate from the repository root with:

```sh
tools/scrape-arlan-vault.pl
```

`CHECKSUMS.sha256` covers the extracted snapshot except itself. This is reference material,
not compiled workspace code and not yet a claim of Rats feature parity.
README
}

sub mit_license {
    return <<'LICENSE';
MIT License

Copyright (c) Arlan Marat

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
LICENSE
}

sub checksums {
    my ($root) = @_;
    my @files;
    my @queue = ($root);
    while (@queue) {
        my $path = shift @queue;
        if (-d $path) {
            opendir my $dh, $path or die "open directory $path: $!\n";
            push @queue, map { File::Spec->catfile($path, $_) }
                grep { $_ ne '.' && $_ ne '..' } readdir $dh;
            closedir $dh;
        } elsif (-f $path && $path !~ /CHECKSUMS\.sha256$/) {
            push @files, $path;
        }
    }
    my $result = '';
    for my $path (sort @files) {
        open my $fh, '<:raw', $path or die "read $path: $!\n";
        my $digest = Digest::SHA->new(256)->addfile($fh)->hexdigest;
        close $fh;
        my $relative = File::Spec->abs2rel($path, $root);
        $result .= "$digest  $relative\n";
    }
    return $result;
}
