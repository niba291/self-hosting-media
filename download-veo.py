# -*- coding: utf-8 -*-

import argparse
import os
import re
import time
from pathlib import Path
from urllib.parse import parse_qs, urlparse

import requests
from bs4 import BeautifulSoup

URL = os.environ.get("SCRAPER_URL", "https://hentaird.tv/").rstrip("/")
URL_API = os.environ.get("API_URL", "http://127.0.0.1:8081/api").rstrip("/")
API_TIMEOUT = int(os.environ.get("API_TIMEOUT", "30"))
API_SYNC_TIMEOUT = int(os.environ.get("API_SYNC_TIMEOUT", "120"))
API_SYNC_INTERVAL = float(os.environ.get("API_SYNC_INTERVAL", "1"))
OUTPUT_DIR = Path(os.environ.get("OUTPUT_DIR", "/srv/data/media/hentai"))
HEADERS = {
    "User-Agent": "Mozilla/5.0",
    "Accept": "text/html,application/xhtml+xml",
}


def request_url(url):
    response = requests.get(url, headers=HEADERS, timeout=30)

    if response.status_code == 404:
        return None

    soup = BeautifulSoup(response.text, "html.parser")

    return soup


def is_valid_domain(url, domain):
    hostname = urlparse(url).hostname

    return hostname == domain


def get_last_page():
    response = requests.get(
        f"{URL}/hentai-lista/?orden=recientes&page=1",
        headers=HEADERS,
        timeout=30,
    )

    response.raise_for_status()

    soup = BeautifulSoup(response.text, "html.parser")
    pagination = soup.select_one(".hrd-paginacion")

    if not pagination:
        return 1

    pages = []

    for link in pagination.select("a[href]"):
        params = parse_qs(urlparse(link["href"]).query)

        if "page" in params:
            pages.append(int(params["page"][0]))

    return max(pages, default=1)


def download_video(url, target):
    soup = request_url(url)

    if soup is None:
        return False

    btn = soup.select_one(".btn-secondary")

    if btn is None:
        return False

    link = btn.get("href", "")

    if not link:
        return False

    response = requests.get(
        link,
        headers=HEADERS,
        stream=True,
        timeout=60,
    )

    if response.status_code == 404:
        return False

    response.raise_for_status()
    target.parent.mkdir(parents=True, exist_ok=True)
    temp = target.with_name(f"{target.name}.part")

    try:
        with open(temp, "wb") as file:
            for chunk in response.iter_content(chunk_size=1024 * 1024):
                if chunk:
                    file.write(chunk)

        temp.replace(target)
    except Exception:
        temp.unlink(missing_ok=True)
        raise

    print(f"Guardado: {target}")
    return True


def get_link_download(url):
    soup = request_url(url)

    if soup is None:
        return None

    table = soup.select_one("table")

    if not table:
        return None

    headers = [
        th.get_text(strip=True).lower()
        for th in table.select("thead th")
    ]

    try:
        index = headers.index("enlace")
    except ValueError:
        return None

    result = None

    for row in table.select("tbody tr"):
        columns = row.select("td")

        if len(columns) <= index:
            continue

        link = columns[index].select_one("a")

        if link is None:
            continue

        href = link.get("href", "")

        if is_valid_domain(href, "voe.sx"):
            download_url = href.replace("voe.sx", "allisonargueworker.com").rstrip("/")
            result = f"{download_url}/download"

    return result


def get_details(url):
    time.sleep(2)
    soup = request_url(url)

    if soup is None:
        return None

    descriptions = soup.select_one(".hrd-sinopsis")
    chapters = soup.select_one(".hrd-capitulos")

    return {
        "description": descriptions.get_text(" ", strip=True) if descriptions else None,
        "chapters": [
            {
                "title": a.get_text(" ", strip=True),
                "url": a.get("href"),
            }
            for a in chapters.select("a")
        ]
        if chapters
        else [],
    }


def get_list(index=1):
    soup = request_url(f"{URL}/hentai-lista/?orden=recientes&page={index}")

    if soup is None:
        raise RuntimeError(f"No se pudo obtener la página {index}")

    container = soup.select_one(".hrd-portadas")

    if not container:
        return []

    results = []

    for portada in container.select("a.hrd-portada"):
        link = portada.get("href")
        title = portada.select_one("h3")
        image = portada.select_one(".hrd-img")
        genres = portada.select_one(".hrd-generos")
        details = get_details(link)

        if details is None:
            continue

        results.append(
            {
                "url": link,
                "title": title.get_text(strip=True) if title else None,
                "image": image.get("src") if image else None,
                "genres": genres.get_text(strip=True).split(", ") if genres else [],
                **details,
            }
        )

    return results


def sanitize_name(name, fallback="video"):
    name = re.sub(r'[<>:"/\\|?*\x00-\x1f]', "_", name or "")
    name = re.sub(r"\s+", " ", name).strip().strip(".")
    return name[:100] or fallback


def build_folder_name(item):
    return sanitize_name(item.get("title"), "video")


def build_filename(item, chapter):
    item_title = item.get("title") or "video"
    chapter_title = chapter.get("title") or ""
    name = (
        item_title
        if not chapter_title or chapter_title == item_title
        else f"{item_title} - {chapter_title}"
    )
    return f"{sanitize_name(name)}.mp4"


def api_request(method, path, **kwargs):
    response = requests.request(
        method,
        f"{URL_API.rstrip('/')}/{path.lstrip('/')}",
        timeout=API_TIMEOUT,
        **kwargs,
    )
    response.raise_for_status()
    return response.json()


def api_title_from_folder(folder_name):
    title = " ".join(part for part in re.split(r"[_.]", folder_name) if part)
    return title.strip() or folder_name


def api_title_from_filename(filename):
    title = Path(filename).stem.replace("_", " ").replace(".", " ").strip()
    return title or Path(filename).stem


def build_tags(item):
    tags = []

    for genre in item.get("genres") or []:
        tag = re.sub(r"\s+", " ", genre).strip()

        if tag and tag.casefold() not in {value.casefold() for value in tags}:
            tags.append(tag)

    return tags


def find_api_container(folder_name):
    title = api_title_from_folder(folder_name)
    data = api_request(
        "GET",
        "media",
        params={
            "q": title,
            "onlyContainers": "true",
            "pageSize": 100,
        },
    )

    candidates = [
        item
        for item in data.get("items", [])
        if (item.get("title") or "").strip().casefold() == title.casefold()
    ]

    for candidate in candidates:
        detail = api_request("GET", f"media/{candidate['id']}")
        path = (detail.get("path") or "").replace("\\", "/").rstrip("/")

        if path.rsplit("/", 1)[-1] == folder_name:
            return detail

    return None


def wait_for_container(folder_name):
    deadline = time.monotonic() + API_SYNC_TIMEOUT
    announced = False

    while True:
        try:
            media = find_api_container(folder_name)
        except (requests.RequestException, ValueError) as error:
            if not announced:
                print(f"Esperando a la API para {folder_name}: {error}")
                announced = True
            media = None

        if media is not None:
            return media

        if time.monotonic() >= deadline:
            return None

        if not announced:
            print(f"Esperando a que la API importe la colección: {folder_name}")
            announced = True

        time.sleep(API_SYNC_INTERVAL)


def list_api_children(container_id):
    children = []
    page = 1

    while True:
        data = api_request(
            "GET",
            "media",
            params={
                "parentId": container_id,
                "includeContainers": "false",
                "page": page,
                "pageSize": 100,
            },
        )
        children.extend(data.get("items", []))

        if not data.get("hasMore"):
            return children

        page += 1


def find_api_video(container_id, filename):
    title = api_title_from_filename(filename)

    for item in list_api_children(container_id):
        if (item.get("title") or "").strip().casefold() != title.casefold():
            continue

        detail = api_request("GET", f"media/{item['id']}")
        path = (detail.get("path") or "").replace("\\", "/")

        if path.rsplit("/", 1)[-1] == filename:
            return detail

    return None


def wait_for_videos(container_id, filenames):
    remaining = list(dict.fromkeys(filenames))
    found = {}

    if not remaining:
        return found

    deadline = time.monotonic() + API_SYNC_TIMEOUT
    announced = False

    while remaining:
        for filename in remaining[:]:
            try:
                video = find_api_video(container_id, filename)
            except (requests.RequestException, ValueError) as error:
                if not announced:
                    print(f"Esperando a los vídeos en la API: {error}")
                    announced = True
                video = None

            if video is not None:
                found[filename] = video
                remaining.remove(filename)

        if not remaining or time.monotonic() >= deadline:
            break

        if not announced:
            print(f"Esperando a que la API importe los vídeos ({len(remaining)} pendientes)")
            announced = True

        time.sleep(API_SYNC_INTERVAL)

    return found


def sync_item_to_api(item, filenames):
    folder_name = build_folder_name(item)
    description = (item.get("description") or "").strip() or None
    tags = build_tags(item)
    collection_payload = {"tags": tags}

    if description:
        collection_payload["description"] = description

    if not tags and not description:
        print(f"Sin metadatos para sincronizar: {folder_name}")
        return

    media = wait_for_container(folder_name)

    if media is None:
        print(f"No se encontró en la API: {folder_name}")
        return

    try:
        api_request("PATCH", f"media/{media['id']}", json=collection_payload)
        print(f"Metadatos actualizados en la colección (id {media['id']}): {folder_name}")
    except (requests.RequestException, ValueError) as error:
        print(f"Error actualizando la colección {folder_name}: {error}")

    if not tags or not filenames:
        return

    videos = wait_for_videos(media["id"], filenames)
    video_payload = {"tags": tags}

    for filename, video in videos.items():
        try:
            api_request("PATCH", f"media/{video['id']}", json=video_payload)
            print(f"Tags actualizados en el vídeo (id {video['id']}): {filename}")
        except (requests.RequestException, ValueError) as error:
            print(f"Error actualizando el vídeo {filename}: {error}")

    for filename in filenames:
        if filename not in videos:
            print(f"No se encontró el vídeo en la API: {filename}")


def download_item(item):
    chapters = item.get("chapters") or [
        {"title": item.get("title"), "url": item.get("url")}
    ]
    downloaded = []

    for chapter in chapters:
        chapter_url = chapter.get("url")

        if not chapter_url:
            continue

        folder = OUTPUT_DIR / build_folder_name(item)
        target = folder / build_filename(item, chapter)

        if target.exists():
            print(f"Ya existe: {target}")
            downloaded.append(target.name)
            continue

        try:
            download_url = get_link_download(chapter_url)
        except requests.RequestException as error:
            print(f"Error obteniendo enlace {chapter_url}: {error}")
            continue

        if not download_url:
            label = chapter.get("title") or item.get("title") or chapter_url
            print(f"Sin enlace: {label}")
            continue

        try:
            if download_video(download_url, target):
                downloaded.append(target.name)
        except requests.RequestException as error:
            print(f"Error descargando {chapter_url}: {error}")

    if downloaded:
        sync_item_to_api(item, downloaded)


def env_int(name):
    value = os.environ.get(name)

    if value is None or not value.strip():
        return None

    try:
        return int(value)
    except ValueError as error:
        raise SystemExit(f"La variable {name} debe ser un número entero") from error


def find_item_start_index(items, start_item):
    if start_item is None:
        return 0

    value = str(start_item).strip()

    if not value:
        return 0

    if value.isdigit():
        position = int(value) - 1

        if 0 <= position < len(items):
            return position

        print(
            f"Aviso: el item {value} está fuera de rango "
            f"(1..{len(items)}); buscando por título/URL"
        )

    needle = value.casefold()

    for index, item in enumerate(items):
        url = (item.get("url") or "").casefold()
        title = (item.get("title") or "").casefold()

        if needle in url or needle in title:
            return index

    print(
        f"Aviso: no se encontró el item '{value}' en la página; "
        "se empieza desde el primero"
    )
    return 0


def download_all(start_page=None, start_item=None):
    OUTPUT_DIR.mkdir(parents=True, exist_ok=True)
    last_page = get_last_page()
    first_page = last_page if start_page is None else min(max(start_page, 1), last_page)

    if start_page is None:
        print(f"Iniciando en la última página: {last_page}")
    else:
        print(
            f"Iniciando en la página {first_page} de {last_page} "
            "y descendiendo hasta la página 1"
        )

    for page in range(first_page, 0, -1):
        items = get_list(page)

        if not items:
            continue

        start_index = 0

        if page == first_page and start_item is not None:
            start_index = find_item_start_index(items, start_item)
            print(
                f"Empezando en la página {page}, item {start_index + 1}/{len(items)}"
            )

        for item_index in range(start_index, len(items)):
            item = items[item_index]
            title = item.get("title") or item.get("url") or "sin título"
            print(
                f"[Página {page}/{last_page} · Item {item_index + 1}/{len(items)}] {title}"
            )
            download_item(item)

        time.sleep(2)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(
        description="Descarga la página y sincroniza metadatos con la API."
    )
    parser.add_argument(
        "--start-page",
        type=int,
        default=env_int("START_PAGE"),
        help=(
            "Página donde continuar (se recorre desde ahí hacia abajo). "
            "También se puede usar la variable START_PAGE."
        ),
    )
    parser.add_argument(
        "--start-item",
        default=os.environ.get("START_ITEM") or None,
        help=(
            "Item de esa página donde empezar: número 1-based, título o URL "
            "(se empieza desde ese item incluido). También se puede usar START_ITEM."
        ),
    )
    args = parser.parse_args()
    download_all(start_page=args.start_page, start_item=args.start_item)
