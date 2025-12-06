use serde_json::json;

pub fn get_success_message() -> serde_json::Value {
    json!({
            "type": "flex",
            "altText": "This is a Flex Message",
            "contents": {
      "type": "bubble",
      "hero": {
        "type": "image",
        "url": "https://cdn-icons-png.flaticon.com/128/3135/3135706.png",
        "size": "full",
        "aspectRatio": "2:1",
        "aspectMode": "fit",
        "position": "relative"
      },
      "body": {
        "type": "box",
        "layout": "vertical",
        "contents": [
          {
            "type": "text",
            "text": "Transaction Saved!",
            "weight": "bold",
            "size": "xl",
            "color": "#1DB446"
          },
          {
            "type": "box",
            "layout": "vertical",
            "margin": "lg",
            "spacing": "sm",
            "contents": [
              {
                "type": "box",
                "layout": "baseline",
                "spacing": "sm",
                "contents": [
                  {
                    "type": "text",
                    "text": "Name",
                    "color": "#aaaaaa",
                    "size": "sm",
                    "flex": 2
                  },
                  {
                    "type": "text",
                    "text": "{{transaction_name}}",
                    "wrap": true,
                    "color": "#666666",
                    "size": "sm",
                    "flex": 5
                  }
                ]
              },
              {
                "type": "box",
                "layout": "baseline",
                "spacing": "sm",
                "contents": [
                  {
                    "type": "text",
                    "text": "Amount",
                    "color": "#aaaaaa",
                    "size": "sm",
                    "flex": 2
                  },
                  {
                    "type": "text",
                    "text": "{{money_amount}} THB",
                    "wrap": true,
                    "color": "#666666",
                    "size": "sm",
                    "flex": 5
                  }
                ]
              }
            ]
          },
          {
            "type": "separator",
            "margin": "xl"
          },
          {
            "type": "text",
            "text": "✅ Your transaction has been saved successfully.",
            "margin": "xl",
            "wrap": true,
            "color": "#1DB446",
            "align": "center",
            "size": "sm"
          }
        ]
      },
      "styles": {
        "footer": {
          "separator": true
        }
      }
    }
        })
}
