import json
import sys
import requests

# The base URL for the YGOPRODeck API's card information endpoint
API_URL = "https://db.ygoprodeck.com/api/v7/cardinfo.php"


def get_cards_data(set_name):
    """
    Fetches all card data for a specific set code from the YGOPRODeck API.
    """
    params = {
        'cardset': set_name,
        'sort': 'id'
    }

    print(f"Requesting card data for set code {set_name}...\n")

    try:
        response = requests.get(API_URL, params=params, timeout=5)
        response.raise_for_status()

        data = response.json()

        if 'data' in data:
            cards = data['data']
            print(
                f"Successfully retrieved {len(cards)} cards from set {set_name}\n")
            return cards

        print(
            f"Error: 'data' key not found in API response for set {set_name}\n")
        if 'error' in data:
            print(f"API Error Message: {data['error']}\n")
        return None

    except requests.exceptions.HTTPError as errh:
        print(f"Http Error: {errh}\n")
    except requests.exceptions.RequestException as err:
        print(f"An unexpected error occurred: {err}\n")
    except json.JSONDecodeError:
        print("Error: Could not decode JSON response\n")

    return None


if __name__ == "__main__":

    if len(sys.argv) < 2:
        print("Error: Please provide the YGO set name as a command-line argument.")
        print('Usage:\n\tpython get_cards.py "Metal Raiders"')
        sys.exit(1)

    set_name = sys.argv[1].upper()

    set_cards = get_cards_data(set_name)

    if set_cards:
        OUTPUT_FILENAME = f"./cards_raw/{set_name}_cards.json"

        try:
            with open(OUTPUT_FILENAME, 'w', encoding='utf-8') as f:
                json.dump(set_cards, f, ensure_ascii=False, indent=4)

            print(f"Data successfully saved to {OUTPUT_FILENAME}\n")

        except IOError as e:
            print(f"Error writing to file: {e}\n")

    else:
        print("Failed to retrieve card data\n")
